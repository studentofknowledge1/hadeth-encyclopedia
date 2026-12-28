// The trees of the app (the reference works', a book's contents) as TreeLevel draws them: light buttons, a level
// fetched when it is first opened, a long level a page at a time. PrimeVue's Tree was put aside: each of its nodes,
// when mounted, walks every node of the tree (TreeNode.setAllNodesTabIndexes), so a level of n items costs n² DOM
// writes: 3,730 Companions took 29 s to show, 1,000 items 33 s under jsdom against 16 ms here.

/** What a tree's item must have: an id, and whether it has nothing under it. */
export interface Leafy {
  id: number;
  is_leaf: boolean | null;
  /** the narrator it is (the tree of the chains): his card is on his name */
  rawy_id?: number | null;
}

/** An item as a tree holds it: its children fetched when it is first opened. */
export interface Branch<T extends Leafy = Leafy> {
  item: T;
  label: string;
  open: boolean;
  children?: Branch<T>[];
}

/** Opens the branches along `ids` (the root first), fetching each level with `fetch`; the last one found is returned. */
export async function openPath<T extends Leafy>(
  level: Branch<T>[],
  ids: number[],
  fetch: (b: Branch<T>) => Promise<Branch<T>[]>,
): Promise<Branch<T> | undefined> {
  let last: Branch<T> | undefined;
  for (const id of ids) {
    const found = level.find((b) => b.item.id === id);
    if (found === undefined) break;
    found.children ??= await fetch(found);
    found.open = true;
    last = found;
    level = found.children;
  }
  return last;
}
