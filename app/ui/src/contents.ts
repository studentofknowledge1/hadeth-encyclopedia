// The contents of the book («الفهرس») beside its text, in each tab: shown in a book opened to be read (from the books'
// screen, or as a book), folded when a text is reached from elsewhere (a search's result, a reference, a link). They fold
// once the person works in the text (work.ts); «إظهار الفهرس» brings them back. A tab keeps them as they were left.
import { reactive } from "vue";

interface Contents {
  shown: boolean;
  /** counts the times they were asked for */
  asked: number;
}
const tabs = reactive(new Map<number, Contents>());

/** A window narrower than this starts with the contents folded, so that the text has the room. */
const ROOMY = 1100;

export const contentsShown = (tab: number): boolean => tabs.get(tab)?.shown ?? false;
export const contentsAsked = (tab: number): number => tabs.get(tab)?.asked ?? 0;

export function showContents(tab: number): void {
  tabs.set(tab, { shown: true, asked: contentsAsked(tab) + 1 });
}
export function foldContents(tab: number): void {
  tabs.set(tab, { shown: false, asked: contentsAsked(tab) });
}
/** A book is opened to be read in the tab. */
export function startReading(tab: number): void {
  if (window.innerWidth >= ROOMY) showContents(tab);
  else foldContents(tab);
}
