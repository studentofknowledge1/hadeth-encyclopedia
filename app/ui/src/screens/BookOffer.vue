<script lang="ts">
import { shallowRef } from "vue";
import { get } from "../api";
import { filterable, filterBy } from "../arabic";

/** The app's books that are no hadith book (the commentaries, the lexicons, the books of the sciences), read once. */
const others = shallowRef<{ id: number; title: string }[]>([]);
let asked: Promise<unknown> | undefined;
const OTHER_BOOKS = 1;
function readOthers(): void {
  asked ??= get("/v1/book-categories/{root}/books", { root: OTHER_BOOKS }).then(
    (rows) => (others.value = rows.map((b) => ({ id: b.book_id, title: b.title }))),
    () => (asked = undefined),
  );
}
/** For the tests: the books read again. */
export function forgetBooks(): void {
  asked = undefined;
  others.value = [];
}
</script>

<script setup lang="ts">
// What was typed in a list and is not in it, but is the name of a book of the app («فتح المغيث» looked for among the
// books that are searched, or among the terms): the book offered, a click away. Else what the slot says.
import { computed, onMounted } from "vue";
import { open } from "../router";

const props = defineProps<{ query: string; say: string }>();
const AT_MOST = 4;
const LETTERS = 3;
const found = computed(() => (props.query.trim().length < LETTERS ? [] : filterBy(filterable(others.value, (b) => b.title), props.query).slice(0, AT_MOST)));
onMounted(readOthers);
</script>

<template>
  <p
    v-if="found.length > 0"
    class="book-offer muted"
    data-robotframework-id="book-offer"
  >
    {{ say }}
    <a
      v-for="b in found"
      :key="b.id"
      :href="'#/book/' + b.id"
      data-robotframework-id="book-offer-open"
      @mousedown.prevent
      @click.prevent="open('/book/' + b.id)"
    ><i class="pi pi-book" /> {{ b.title }}</a>
  </p>
  <slot v-else />
</template>

<style scoped>
.book-offer {
  display: flex;
  flex-wrap: wrap;
  gap: 0.2rem 0.8rem;
  margin: 0;
  padding: 0.4rem 0.6rem;
}
</style>
