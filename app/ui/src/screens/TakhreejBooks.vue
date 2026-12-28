<script setup lang="ts">
// «في كتب التخريج والعلل»: where the takhreej and ilal books speak of a hadith (/v1/hadith/{id}/takhreej-books), in the
// order it gives (by the death of the book's author): each book once, with the part
// and page of each of its passages. Each part and page
// is a reference (ReferenceLink.vue): resting on it shows the passage in its card, marked when the data names it; a
// click opens the book there in a new tab. The services panel's «التخريج» and the التخريج screen show it under the
// hadith of the takhreej; a long list comes a page at a time (no hadith has more than 34).
import { computed, ref, watch } from "vue";
import type { Schemas } from "../api";
import { placeText } from "../refCard";
import { PAGE_SIZE } from "../pager";
import ListPager from "./ListPager.vue";
import ReferenceLink from "./ReferenceLink.vue";

type Ref = Schemas["SayRef"];

const props = defineProps<{ refs: readonly Ref[] }>();

const page = ref(1);
watch(() => props.refs, () => (page.value = 1));

/** The references of the page shown, a book's run together. */
const books = computed(() => {
  const out: { book: number; title: string; refs: Ref[] }[] = [];
  for (const r of props.refs.slice((page.value - 1) * PAGE_SIZE, page.value * PAGE_SIZE)) {
    const last = out[out.length - 1];
    if (last !== undefined && last.book === r.book_id) last.refs.push(r);
    else out.push({ book: r.book_id, title: r.book_title ?? "", refs: [r] });
  }
  return out;
});
</script>

<template>
  <ul
    class="tbooks"
    data-robotframework-id="takhreej-books"
  >
    <li
      v-for="(b, i) in books"
      :key="`${b.book}-${i}`"
      data-robotframework-id="takhreej-book"
      :data-book="b.book"
    >
      <span class="title">{{ b.title }}</span>
      <span class="at">
        <ReferenceLink
          v-for="r in b.refs"
          :key="r.node_id"
          :node="r.node_id"
          :links="r.link_ids"
          :book="r.book_title"
          :part="r.part"
          :page="r.page"
          :number="r.hadith_number"
          data-robotframework-id="takhreej-book-ref"
        ><i class="pi pi-book" /> {{ placeText({ book: null, part: r.part, page: r.page, number: r.hadith_number }) }}</ReferenceLink>
      </span>
    </li>
  </ul>
  <ListPager
    :page="page"
    :total="refs.length"
    label="صفحات كتب التخريج والعلل"
    data-robotframework-id="takhreej-books-pager"
    @update:page="(p: number) => (page = p)"
  />
</template>

<style scoped>
.tbooks {
  list-style: none;
  margin: 0;
  padding: 0;
}
.tbooks li {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0.3rem 0.8rem;
  padding: 0.45rem 0.25rem;
  border-bottom: 1px solid var(--border);
}
.tbooks li:last-child {
  border-bottom: 0;
}
.title {
  font-weight: 600;
}
.at {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 0.2rem 0.9rem;
}
</style>
