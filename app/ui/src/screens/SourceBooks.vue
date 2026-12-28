<script setup lang="ts">
// The sources of an addition of «متن مجمع» (compound.ts): each book once, with the part, page
// and number of each of its hadiths, a reference each (ReferenceLink.vue): its card on hover, the hadith on a click.
import type { SourceBook } from "../compound";
import { placeText } from "../refCard";
import ReferenceLink from "./ReferenceLink.vue";

defineProps<{ books: readonly SourceBook[] }>();
</script>

<template>
  <span
    v-for="(b, n) in books"
    :key="n"
    class="source-book"
    data-robotframework-id="compound-book"
  ><b>{{ b.title }}</b>{{ " " }}<template
    v-for="(p, i) in b.places"
    :key="i"
  >{{ i > 0 ? "، " : "" }}<ReferenceLink
    :node="p.node"
    :book="p.book"
    :part="p.part"
    :page="p.page"
    :number="p.number"
    data-robotframework-id="compound-source"
  >{{ placeText({ ...p, book: null }) }}</ReferenceLink></template></span>
</template>

<style scoped>
.source-book {
  display: block;
  font-family: var(--ui-font);
  font-size: 0.88rem;
  line-height: 1.8;
  text-align: start;
}
.source-book b {
  font-weight: 600;
}
</style>
