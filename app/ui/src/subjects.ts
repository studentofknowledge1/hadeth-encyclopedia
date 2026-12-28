// The topics of the topic tree (21,994), read once a session (`GET /v1/subjects`, about 1.5 MB). As a picker finds them:
// in the tree's order (each topic after the one above it, siblings in the tree's order), each with the titles of the
// topics above it, which say where it sits; folded once for the filter (arabic.ts). As المواضيع shows them: a tree, each
// level at hand without a call.
import { get, type Schemas } from "./api";
import { filterable, type Filterable } from "./arabic";
import { ar } from "./prefs";

export interface SubjectEntry {
  id: number;
  title: string;
  /** the titles of the topics above it, from the top, the tree's root («الحديث الشريف») left out */
  path: string[];
}

/** The rows of the API in the tree's order, depth first; a topic whose parent is not there is put at the top. */
export function subjectEntries(rows: readonly Schemas["Subject"][]): SubjectEntry[] {
  const ids = new Set(rows.map((r) => r.id));
  const children = new Map<number, Schemas["Subject"][]>();
  for (const r of rows) {
    const parent = ids.has(r.parent_id) && r.parent_id !== r.id ? r.parent_id : 0;
    const level = children.get(parent) ?? [];
    level.push(r);
    children.set(parent, level);
  }
  const roots = children.get(0) ?? [];
  // the tree has one root (parent 0), its title: its children are the top topics
  const rooted = rows.filter((r) => r.parent_id === 0);
  const top = rooted.length === 1 && rooted[0] !== undefined ? rooted[0].id : null;
  const out: SubjectEntry[] = [];
  const seen = new Set<number>();
  const walk = (start: Schemas["Subject"][], above: string[]): void => {
    // an explicit stack: 16 levels in the data, but a cycle or a deep chain must not overflow
    const stack: [Schemas["Subject"], string[]][] = [...start].reverse().map((r) => [r, above]);
    while (stack.length > 0) {
      const [r, path] = stack.pop() as [Schemas["Subject"], string[]];
      if (seen.has(r.id)) continue;
      seen.add(r.id);
      const title = (r.title ?? "").trim() || `#${ar(r.id)}`;
      const isTop = r.id === top;
      if (!isTop) out.push({ id: r.id, title, path });
      const under = isTop ? path : [...path, title];
      for (const c of [...(children.get(r.id) ?? [])].reverse()) stack.push([c, under]);
    }
  };
  walk(roots, []);
  // topics in a cycle have no way down from the top: listed after the rest
  const left = rows.filter((r) => !seen.has(r.id));
  for (const r of left) walk([r], []);
  return out;
}

type Row = Schemas["Subject"];
let rows: Promise<Row[]> | null = null;
/** The rows of the API, read once (a failed read is tried again at the next call). */
function subjectRows(): Promise<Row[]> {
  rows ??= get("/v1/subjects").catch((e: unknown) => {
    rows = null;
    throw e;
  });
  return rows;
}

/** A topic among those around it. */
export interface Topic {
  id: number;
  title: string;
  /** the topic over it; none over the tree's root */
  over: Topic | null;
  under: Topic[];
}
export interface TopicTree {
  root: Topic;
  of: Map<number, Topic>;
}

/** The rows of the API as a tree. None when they have no one root. */
export function topicTree(all: readonly Row[]): TopicTree | null {
  const of = new Map<number, Topic>(all.map((r) => [r.id, { id: r.id, title: (r.title ?? "").trim() || `#${ar(r.id)}`, over: null, under: [] }]));
  let root: Topic | null = null;
  for (const r of all) {
    const t = of.get(r.id) as Topic;
    if (r.parent_id === 0) root ??= t;
    else {
      t.over = of.get(r.parent_id) ?? null;
      t.over?.under.push(t);
    }
  }
  return root === null ? null : { root, of };
}

/** The way down to a topic, from under the root to itself; none for the root, or a topic that does not hang from it. */
export function topicWay(tree: TopicTree, id: number): Topic[] {
  const way: Topic[] = [];
  let t = tree.of.get(id) ?? null;
  for (; t !== null && t !== tree.root && !way.includes(t); t = t.over) way.unshift(t);
  return t === tree.root ? way : [];
}

let tree: Promise<TopicTree | null> | null = null;
/** The topics as a tree, made once (a failed read is tried again at the next call). */
export function topics(): Promise<TopicTree | null> {
  tree ??= subjectRows().then(topicTree, (e: unknown) => {
    tree = null;
    throw e;
  });
  return tree;
}

const counts = new Map<number, number>();
/** How many texts each of these topics has with the topics under it, asked once a session, all of them together. */
export async function topicCounts(of: readonly Topic[]): Promise<ReadonlyMap<number, number>> {
  await Promise.all(
    of.filter((t) => !counts.has(t.id)).map(async (t) => void counts.set(t.id, (await get("/v1/subjects/{id}/count", { id: t.id })).texts)),
  );
  return new Map(counts);
}

let byId: Promise<Map<number, Row>> | null = null;

/** The way down to a topic, from the tree's root to itself; none when the tree does not have it. */
export async function subjectWay(id: number): Promise<{ id: number; title: string }[]> {
  byId ??= subjectRows().then(
    (all) => new Map(all.map((r) => [r.id, r])),
    (e: unknown) => {
      byId = null;
      throw e;
    },
  );
  const of = await byId;
  const way: { id: number; title: string }[] = [];
  for (let r = of.get(id); r !== undefined && !way.some((w) => w.id === r?.id); r = of.get(r.parent_id)) {
    way.unshift({ id: r.id, title: (r.title ?? "").trim() || `#${ar(r.id)}` });
  }
  return way;
}

let read: Promise<Filterable<SubjectEntry>> | null = null;

/** The topics, read once (a failed read is tried again at the next call), found by their titles. */
export function subjectList(): Promise<Filterable<SubjectEntry>> {
  read ??= subjectRows().then(
    (all) => filterable(subjectEntries(all), (s) => s.title),
    (e: unknown) => {
      read = null;
      throw e;
    },
  );
  return read;
}

/** Forgets the topics read (for the tests). */
export function forgetSubjects(): void {
  rows = byId = read = tree = null;
  counts.clear();
}
