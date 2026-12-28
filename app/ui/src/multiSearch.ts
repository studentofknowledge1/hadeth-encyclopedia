// The criteria of بحث نصي's multi search that are not words: a topic, with the topics under it or alone. Every hit meets them all, and
// the words too. Kept for the session, as the search's own phrases are, and added from بحث نصي or from another screen.
import { reactive } from "vue";
import { open } from "./router";

/** A topic of the topic tree as a criterion: `only` the topic alone, without the topics under it. */
export interface TopicCriterion {
  id: number;
  title: string;
  only: boolean;
}

/** A narrator as a criterion: his hadiths, those with a chain he is in. */
export interface NarratorCriterion {
  id: number;
  name: string;
}

export const multi = reactive({
  topics: [] as TopicCriterion[],
  narrators: [] as NarratorCriterion[],
  /** a criterion was added from another screen: بحث نصي searches as soon as it is shown */
  pending: false,
});

/** A topic added (or its choice changed, when it is there already: once each). */
export function addTopic(t: TopicCriterion): void {
  const at = multi.topics.findIndex((x) => x.id === t.id);
  multi.topics = at < 0 ? [...multi.topics, t] : multi.topics.map((x, i) => (i === at ? t : x));
}

/** A narrator added (once). */
export function addNarrator(n: NarratorCriterion): void {
  if (!multi.narrators.some((x) => x.id === n.id)) multi.narrators = [...multi.narrators, n];
}

/** From another screen: the topic is added to the multi search, and بحث نصي is shown with it, searched. */
export function searchWithTopic(t: TopicCriterion): void {
  addTopic(t);
  multi.pending = true;
  open("/search");
}

/** From another screen: the narrator is added to the multi search, and بحث نصي is shown with it, searched. */
export function searchWithNarrator(n: NarratorCriterion): void {
  addNarrator(n);
  multi.pending = true;
  open("/search");
}
