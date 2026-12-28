// The chain tree of a hadith (talib-core's `chain-tree`): what is shown and where. The screen
// (screens/ChainTreeScreen.vue) draws it; this module only decides: the madār, which nodes are
// open, and the place of each visible node. The Companion is on the right (an Arabic line starts there), the compilers
// on the left, a column per link of the chain, a row per visible end.
import type { Schemas } from "./api";

export type TreeNode = Schemas["TreeNode"];
export type ChainTree = Schemas["ChainTree"];
export type TreeNarrator = Schemas["TreeNarrator"];
export type TreeEnd = Schemas["TreeEnd"];

/** A node's children, in the tree's order (the most chains first). */
export function childrenOf(tree: ChainTree): number[][] {
  const out: number[][] = tree.nodes.map(() => []);
  tree.nodes.forEach((n, i) => {
    if (n.parent !== null) out[n.parent]?.push(i);
  });
  return out;
}

/** A node's depth: 0 for a chain's first narrator (the Companion, mostly). */
export function depths(tree: ChainTree): number[] {
  const out: number[] = [];
  tree.nodes.forEach((n, i) => {
    out[i] = n.parent === null ? 0 : (out[n.parent] ?? 0) + 1;
  });
  return out;
}

/** The madār (مدار الحديث) of each first narrator who carries three chains or more: going down from him while a
 * narrator passes everything on to one student, the first who has two students or more (or whose own hadith ends a
 * chain beside a student). Read from the tree as it is: the narrator in whom the chains meet. */
export function madars(tree: ChainTree): Set<number> {
  const kids = childrenOf(tree);
  const out = new Set<number>();
  tree.nodes.forEach((n, i) => {
    if (n.parent !== null || n.chains < 3) return;
    let at = i;
    for (;;) {
      const k = kids[at] ?? [];
      const node = tree.nodes[at];
      if (!node) return;
      if (k.length >= 2 || (k.length === 1 && node.ends.length > 0)) {
        out.add(at);
        return;
      }
      if (k.length === 0) return;
      at = k[0] as number;
    }
  });
  return out;
}

/** Which nodes are open (their students shown) at first: every level while the ends shown stay within `budget`, and
 * always down to the students of the madār, so the place where the chains spread is in view. */
export function initiallyOpen(tree: ChainTree, budget = 40): Set<number> {
  const kids = childrenOf(tree);
  const depth = depths(tree);
  const maxDepth = Math.max(-1, ...depth);
  const shownEnds = (d: number) =>
    tree.nodes.reduce((sum, _, i) => {
      const di = depth[i] ?? 0;
      if (di > d) return sum;
      return sum + (di === d || (kids[i]?.length ?? 0) === 0 ? 1 : 0);
    }, 0);
  let level = 0;
  while (level < maxDepth && shownEnds(level + 1) <= budget) level++;
  for (const m of madars(tree)) level = Math.max(level, (depth[m] ?? 0) + 1);
  const open = new Set<number>();
  tree.nodes.forEach((_, i) => {
    if ((depth[i] ?? 0) < level && (kids[i]?.length ?? 0) > 0) open.add(i);
  });
  return open;
}

/** Every node that has students: the whole tree open. */
export const allOpen = (tree: ChainTree): Set<number> => {
  const kids = childrenOf(tree);
  return new Set(tree.nodes.map((_, i) => i).filter((i) => (kids[i]?.length ?? 0) > 0));
};

export interface Placed {
  i: number;
  depth: number;
  /** The row of its centre, in rows from the top (an end's row; a parent between its first and last child). */
  row: number;
  open: boolean;
  /** Students it has, shown or not. */
  kids: number;
}

/** The visible nodes and their rows: the children of an open node shown, a closed node an end of its own. */
export function place(tree: ChainTree, open: Set<number>): { placed: Placed[]; rows: number; depth: number } {
  const kids = childrenOf(tree);
  const placed: Placed[] = [];
  let next = 0;
  let deepest = 0;
  const visit = (i: number, depth: number): number => {
    deepest = Math.max(deepest, depth);
    const k = kids[i] ?? [];
    const isOpen = open.has(i) && k.length > 0;
    const slot = placed.length;
    placed.push({ i, depth, row: 0, open: isOpen, kids: k.length });
    let row: number;
    if (isOpen) {
      const rows = k.map((c) => visit(c, depth + 1));
      row = ((rows[0] as number) + (rows[rows.length - 1] as number)) / 2;
    } else {
      row = next++;
    }
    (placed[slot] as Placed).row = row;
    return row;
  };
  tree.nodes.forEach((n, i) => {
    if (n.parent === null) visit(i, 0);
  });
  return { placed, rows: next, depth: deepest + 1 };
}

/** The node and every node above it: the chain from it up to the Companion. */
export function lineUp(tree: ChainTree, i: number): Set<number> {
  const out = new Set<number>();
  for (let at: number | null = i; at !== null && !out.has(at); at = tree.nodes[at]?.parent ?? null) out.add(at);
  return out;
}

/** The node and every node under it (`kids`: the tree's `childrenOf`, when it is at hand). */
export function below(tree: ChainTree, i: number, kids: number[][] = childrenOf(tree)): Set<number> {
  const out = new Set<number>();
  const stack = [i];
  while (stack.length) {
    const at = stack.pop() as number;
    out.add(at);
    stack.push(...(kids[at] ?? []));
  }
  return out;
}

/** A narrator's name as the tree shows it: the short name, else the name up to its first comma or colon (the full
 * name, its variants and the sayings on it, are on the card). */
export function shownName(n: TreeNarrator | undefined): string {
  const short = n?.short_name?.trim();
  if (short) return short;
  const full = (n?.name ?? "").split(/[،,:]/)[0]?.trim();
  return full || "راوٍ";
}
