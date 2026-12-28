<script setup lang="ts">
// A reference to a passage of a book («العلل الواردة في الأحاديث النبوية ٧/١١١»): resting the pointer on it, or the
// keyboard, opens its card over the page with the passage marked in its text (../refCard.ts, ReferenceCard.vue); a
// click opens the book at the passage, marked, in a new tab. Give it the node, the passages' links, the book and the
// part and page (and the hadith's number when the node is a hadith). Every reference of the app is one: its words are
// the citation, or the slot's where a place cites it otherwise (a book at the end of a chain, a comment's title); the
// card always heads with the citation.
import { computed } from "vue";
import type { Searched } from "../marks";
import { open } from "../router";
import { closeRefCard, enterRef, leaveRef, placePath, placeText, type Place } from "../refCard";
import { openAt } from "../searched";

const props = withDefaults(defineProps<{
  node: number;
  links?: readonly number[];
  book?: string | null;
  part?: number | null;
  page?: number | null;
  number?: string | null;
  /** the words cited, marked in the card and in the book when they are in no passage the data marks */
  searched?: Searched | null;
}>(), { links: () => [], book: null, part: null, page: null, number: null, searched: null });
defineSlots<{ default?: () => unknown }>();

const place = computed((): Place => ({
  node: props.node,
  links: props.links,
  book: props.book,
  part: props.part,
  page: props.page,
  number: props.number,
  ...(props.searched ? { searched: props.searched } : {}),
}));
const path = computed(() => placePath(place.value));

function go(): void {
  closeRefCard();
  open(path.value);
  if (props.searched) openAt(props.searched);
}
</script>

<template>
  <a
    class="reflink"
    :href="'#' + path"
    :data-node="node"
    @mouseenter="enterRef(place, $event.currentTarget as Element)"
    @mouseleave="leaveRef"
    @focus="enterRef(place, $event.currentTarget as Element, true)"
    @blur="leaveRef"
    @click.prevent="go"
  ><slot><i class="pi pi-book" /> {{ placeText(place) }}</slot></a>
</template>

<style>
/* Not scoped, and light (one class and a tag): a place's own scoped class (a book at the end of a chain) gives the
   look, and these the app's links' when it gives none. */
a.reflink {
  color: var(--muted);
  unicode-bidi: isolate;
}
a.reflink:hover,
a.reflink:focus-visible {
  color: var(--accent);
}
a.reflink > .pi {
  font-size: 0.75rem;
  margin-inline-end: 0.2rem;
}
</style>
