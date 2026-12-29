<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { get } from "../api";
import { open } from "../router";
import { num } from "../prefs";
import { guarded } from "../store";

const counts = ref<{ id: number; title: string | null; count: number }[]>([]);
const totals = ref({ narrators: 0, reporting: 0, books: 0 });

const sorted = computed(() => [...counts.value].sort((a, b) => b.count - a.count));
const biggest = computed(() => Math.max(1, ...counts.value.map((c) => c.count)));

onMounted(async () => {
  const [found, t] = await Promise.all([
    guarded(() => get("/v1/books/narrator-counts")),
    guarded(() => get("/v1/narrators/totals")),
  ]);
  const rows = found ?? [];
  counts.value = rows.map((r) => ({ id: r.id, title: r.title, count: r.narrators_count ?? 0 }));
  totals.value = { narrators: t?.names ?? 0, reporting: t?.reporting ?? 0, books: rows.length };
});
</script>

<template>
  <section
    class="page"
    data-robotframework-id="statistics-screen"
  >
    <div class="page-head">
      <h2>إحصائيات الرواة</h2>
    </div>
    <div class="tiles">
      <div class="tile card">
        <span class="muted">الأعلام في القاعدة</span>
        <b
          class="num"
          data-robotframework-id="statistics-narrators"
          :data-value="totals.narrators"
        >{{ num(totals.narrators) }}</b>
      </div>
      <div class="tile card">
        <span class="muted">الرواة الذين رووا أحاديث</span>
        <b
          class="num"
          data-robotframework-id="statistics-reporting"
          :data-value="totals.reporting"
        >{{ num(totals.reporting) }}</b>
      </div>
      <div class="tile card">
        <span class="muted">الكتب</span>
        <b
          class="num"
          data-robotframework-id="statistics-books"
          :data-value="totals.books"
        >{{ num(totals.books) }}</b>
      </div>
    </div>
    <h3 class="sub">
      عدد الرواة في كل كتاب
    </h3>
    <ul
      class="bars card"
      data-robotframework-id="statistics-table"
    >
      <li
        v-for="c in sorted"
        :key="c.id"
      >
        <a
          :href="'#/book/' + c.id"
          @click.prevent="open(`/book/${c.id}`)"
        >{{ c.title }}</a>
        <span
          class="bar"
          aria-hidden="true"
        ><i :style="{ width: (100 * c.count) / biggest + '%' }" /></span>
        <b class="num">{{ num(c.count) }}</b>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.tiles {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
  gap: 0.75rem;
}
.tile {
  padding: 1rem 1.25rem;
  display: flex;
  flex-direction: column;
}
.tile b {
  font-size: 2rem;
  line-height: 1.4;
  color: var(--accent);
}
.sub {
  margin: 1.5rem 0 0.6rem;
  font-size: 1.1rem;
}
.bars {
  list-style: none;
  margin: 0;
  padding: 0.5rem 1rem;
}
.bars li {
  display: grid;
  grid-template-columns: 14rem 1fr 4.5rem;
  gap: 1rem;
  align-items: center;
  padding: 0.3rem 0;
}
.bars li > a {
  color: var(--text);
}
.bar {
  height: 0.7rem;
  border-radius: 999px;
  background: var(--surface-2);
  overflow: hidden;
}
.bar i {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: 999px;
}
.bars b {
  text-align: end;
}
/* a phone: the bar under the book's name */
@media (max-width: 36rem) {
  .bars li {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0.2rem 1rem;
  }
  .bars .bar {
    grid-row: 2;
    grid-column: 1 / -1;
  }
}
</style>
