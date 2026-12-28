// The long lists are read a page at a time, with numbered pages under each list (one look everywhere: ListPager.vue):
// «السابق ١ [٢] ٣ … ٣٠ التالي» and under it «الصفحة ٢ من ٣٠ | ٥١–١٠٠ من ١٬٤٩٤». 50 rows a page (the search's hits,
// a list of texts and the scholars' cards stay at 20): no one wants 300 rows at once, and fewer rows draw sooner.
// Another filter, order or list starts again from the first page.
import { computed, ref, watch, type ComputedRef, type Ref, type WatchSource } from "vue";

/** The rows of a page of the long lists. */
export const PAGE_SIZE = 50;
/** The rows of a page of the lists of texts and cards, each row a text or a card. */
export const TEXT_PAGE_SIZE = 20;

/** The pages there are for `total` rows (none for none). */
export const pageCount = (total: number, size: number): number => (total > 0 ? Math.ceil(total / size) : 0);

/** The pages to show of `count` around page `current`: the first and the last always, the current page and the one on
 *  each side of it, «…» for each run left out (a run of one page shows that page instead). */
export function pageItems(current: number, count: number): (number | "…")[] {
  if (count <= 1) return count === 1 ? [1] : [];
  const at = Math.min(Math.max(current, 1), count);
  const keep = new Set([1, count, at - 1, at, at + 1].filter((p) => p >= 1 && p <= count));
  const items: (number | "…")[] = [];
  let last = 0;
  for (const p of [...keep].sort((a, b) => a - b)) {
    if (p - last === 2) items.push(last + 1);
    else if (p - last > 2) items.push("…");
    items.push(p);
    last = p;
  }
  return items;
}

export interface Pager {
  /** the page shown, from 1 */
  page: Ref<number>;
  /** the rows of a page */
  size: number;
  /** the index of the first row of the page shown */
  from: ComputedRef<number>;
}

/** A list's page, back to the first when any of `resets` changes (a filter, an order, another list). */
export function usePager(size: number = PAGE_SIZE, resets: WatchSource[] = []): Pager {
  const page = ref(1);
  if (resets.length > 0) watch(resets, () => (page.value = 1));
  return { page, size, from: computed(() => (page.value - 1) * size) };
}

/** The rows of the page shown, kept on the last page when the list grows shorter than it. */
export function pageOf<T>(rows: readonly T[], pager: Pager): T[] {
  const last = Math.max(pageCount(rows.length, pager.size), 1);
  const page = Math.min(pager.page.value, last);
  return rows.slice((page - 1) * pager.size, page * pager.size);
}
