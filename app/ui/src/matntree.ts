// The tree of the texts of a hadith (شجرة المتون, screens/TakhreejScreen.vue): every narration of its takhreej at the end
// of its chain, as the chain tree (chaintree.ts) has them, but the width is the texts': a narrator is a ball, and what
// is drawn is a row per text. This module only decides what the rows and the balls are: talib-core's `takhreej` says
// which narrations there are (each is drawn, also one without a chain in the data), its `chain-tree` how they branch.
import { type ChainTree, childrenOf } from "./chaintree";
import type { Narration } from "./takhreej";

/** A place a chain ends at: its narration. A narration of several chains has its text at the first of them, and at the
 *  others (`again`) only its reference. */
export interface Row {
  key: string;
  hadith: number;
  again: boolean;
  /** the nodes of the chain it ends, the Companion first; none for a narration without a chain */
  path: number[];
}

/** Narrators one after another with no branch between them (their balls side by side), then what comes from the last. */
export interface Stem {
  nodes: number[];
  /** the column of the first of them, from 0 */
  depth: number;
  /** the narrations that end at the last, then the branches from him */
  rows: Row[];
  stems: Stem[];
}

export interface MatnTree {
  stems: Stem[];
  /** every row in the order drawn, those without a chain last */
  rows: Row[];
  /** the rows of the narrations the data has no chain of */
  without: Row[];
  /** how many columns of balls */
  levels: number;
}

/** The tree of the narrations given (all those of the takhreej, or of one of its groups), the balls that lead to none
 *  of them left out. The branch of the hadith itself is the first at every fork, so that its text is at the top and the
 *  texts nearest to it by their chains come next; the other branches as the chain tree has them, the most chains first. */
export function matnTree(tree: ChainTree | null, narrations: readonly Narration[]): MatnTree {
  const wanted = new Set(narrations.map((n) => n.id));
  const rows: Row[] = [];
  const seen = new Set<number>();
  let levels = 0;
  const row = (hadith: number, path: number[], key: string): Row => {
    const r = { key, hadith, again: seen.has(hadith), path };
    seen.add(hadith);
    rows.push(r);
    return r;
  };
  const stems: Stem[] = [];
  if (tree !== null) {
    const kids = childrenOf(tree);
    const node = (i: number): ChainTree["nodes"][number] => tree.nodes[i] as ChainTree["nodes"][number];
    // a node comes before its students, so their answers are known when it is reached from the end
    const leads = tree.nodes.map((n) => n.ends.some((h) => wanted.has(h)));
    for (let i = tree.nodes.length - 1; i >= 0; i--) if (kids[i]?.some((k) => leads[k])) leads[i] = true;
    const branches = (from: number[]): number[] => {
      const those = from.filter((i) => leads[i]);
      return [...those.filter((i) => node(i).own), ...those.filter((i) => !node(i).own)];
    };
    const stem = (first: number, before: number[]): Stem => {
      const nodes = [first];
      let last = first;
      for (;;) {
        const next = branches(kids[last] ?? []);
        if (next.length !== 1 || node(last).ends.some((h) => wanted.has(h))) break;
        last = next[0] as number;
        nodes.push(last);
      }
      const path = [...before, ...nodes];
      levels = Math.max(levels, path.length);
      return {
        nodes,
        depth: before.length,
        rows: node(last).ends.filter((h) => wanted.has(h)).map((h) => row(h, path, `${last}-${h}`)),
        stems: branches(kids[last] ?? []).map((i) => stem(i, path)),
      };
    };
    stems.push(...branches(tree.nodes.flatMap((n, i) => (n.parent === null ? [i] : []))).map((i) => stem(i, [])));
  }
  const without = narrations.filter((n) => !seen.has(n.id)).map((n) => row(n.id, [], `-${n.id}`));
  return { stems, rows, without, levels };
}

/** The groups the narrations are of, by how many each has; a hadith of several groups has them drawn together, or one. */
export function groupsOf(narrations: readonly Narration[]): { id: number; count: number }[] {
  const count = new Map<number, number>();
  for (const n of narrations) for (const g of n.groups) count.set(g, (count.get(g) ?? 0) + 1);
  return [...count].map(([id, c]) => ({ id, count: c })).sort((a, b) => b.count - a.count || a.id - b.id);
}

/** A name without what comes before it in some of its forms: «سنن أبي داود» has the name of «أبو داود». */
const bareName = (s: string): string => s.replace(/(^|\s)(?:ل?أب[وي])\s/g, " ").replace(/\s+/g, " ").trim();

/** The author's name beside the book's title, unless the title has it («صحيح البخاري»). */
export function authorBeside(n: Pick<Narration, "title" | "author">): string | null {
  const author = n.author?.trim() ?? "";
  return author === "" || bareName(n.title).includes(bareName(author)) ? null : author;
}
