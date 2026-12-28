/** The user's comment categories as a tree: each under its parent, siblings in the order they were made. */

interface Node {
  id: number;
  parent_id: number | null;
}

/** A category with how deep it sits (0 at the top). */
export interface Placed<T> {
  cat: T;
  depth: number;
}

/** The categories in the tree's order, each after its parent; one whose parent is not in the list sits at the top, and a
 *  cycle already in a file (none can be made: the API refuses it) is listed at the top once, not followed forever. */
export function treeOrder<T extends Node>(cats: readonly T[]): Placed<T>[] {
  const ids = new Set(cats.map((c) => c.id));
  const children = new Map<number | null, T[]>();
  for (const c of cats) {
    const parent = c.parent_id !== null && ids.has(c.parent_id) ? c.parent_id : null;
    children.set(parent, [...(children.get(parent) ?? []), c]);
  }
  const out: Placed<T>[] = [];
  const seen = new Set<number>();
  const walk = (c: T, depth: number): void => {
    if (seen.has(c.id)) return;
    seen.add(c.id);
    out.push({ cat: c, depth });
    for (const child of children.get(c.id) ?? []) walk(child, depth + 1);
  };
  for (const c of children.get(null) ?? []) walk(c, 0);
  for (const c of cats) walk(c, 0);
  return out;
}

/** The category and every one under it, at any depth: where it cannot be moved to. */
export function heldBy(cats: readonly Node[], id: number): Set<number> {
  const held = new Set([id]);
  for (let grew = true; grew; ) {
    grew = false;
    for (const c of cats) {
      if (c.parent_id !== null && held.has(c.parent_id) && !held.has(c.id)) {
        held.add(c.id);
        grew = true;
      }
    }
  }
  return held;
}
