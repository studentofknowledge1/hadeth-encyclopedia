<script setup lang="ts">
/** The main topics as cards, the first thing المواضيع shows: each with how many texts it has and the first topics under
 *  it, which are links too, so that the second level is one click away. The cards fill the page: a tall one leaves no gap
 *  beside it (columns, not rows). */
import { nextTick, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { countedParts, TEXTS } from "../counted";
import { num } from "../prefs";
import { scroller } from "../router";
import { guarded } from "../store";
import { topicCounts, type Topic } from "../subjects";

const props = defineProps<{ topics: readonly Topic[] }>();
const emit = defineEmits<{ open: [id: number] }>();

/** The topics shown on a card: as many as fill the window, so that each is a click away, and these at least; the rest are
 *  a click on the card away. */
const [LEAST, MOST] = [8, 24];
const first = ref(LEAST);
const list = ref<HTMLElement | null>(null);
async function fill(): Promise<void> {
  const [cards, page] = [list.value, scroller.el];
  if (cards === null || page === null || cards.offsetHeight === 0) return;
  let [fits, over] = [LEAST, MOST + 1];
  while (over - fits > 1) {
    first.value = (fits + over) >> 1;
    await nextTick();
    if (page.scrollHeight <= page.clientHeight) fits = first.value;
    else over = first.value;
  }
  first.value = fits;
}
/** The keyboard on the first card. */
defineExpose({ takeFocus: () => list.value?.querySelector<HTMLElement>("a")?.focus() });
let watched: ResizeObserver | undefined;
onMounted(() => {
  void fill();
  if (typeof ResizeObserver === "undefined" || scroller.el === null) return;
  watched = new ResizeObserver(() => void fill());
  watched.observe(scroller.el);
});
onBeforeUnmount(() => watched?.disconnect());
/** What each main topic is known by at a glance, by its number in the data; another has the sign of a topic. */
const ICONS: Record<number, string> = {
  2: "pi-graduation-cap",
  68: "pi-star",
  1320: "pi-book",
  7984: "pi-verified",
  8333: "pi-directions",
  31639: "pi-heart",
  34650: "pi-key",
  36927: "pi-sun",
  38812: "pi-history",
  39447: "pi-megaphone",
  39468: "pi-home",
  39783: "pi-pencil",
  40020: "pi-wallet",
};

const counts = shallowRef<ReadonlyMap<number, number>>(new Map());
onMounted(async () => (counts.value = (await guarded(() => topicCounts(props.topics))) ?? counts.value));
</script>

<template>
  <ul
    ref="list"
    class="cards"
    data-robotframework-id="subjects-cards"
  >
    <li
      v-for="t in topics"
      :key="t.id"
      class="place"
    >
      <div
        class="card topic"
        data-robotframework-id="subjects-card"
        :data-id="t.id"
      >
        <div class="name">
          <span
            class="sign"
            aria-hidden="true"
          ><i :class="['pi', ICONS[t.id] ?? 'pi-tag']" /></span>
          <h3>
            <a
              class="whole"
              :href="`#/subjects/${t.id}`"
              data-robotframework-id="subjects-card-open"
              :data-id="t.id"
              @click.prevent="emit('open', t.id)"
            >{{ t.title }}</a>
          </h3>
          <span
            class="muted count"
            :class="{ known: counts.has(t.id) }"
            data-robotframework-id="subjects-card-count"
            :data-value="counts.get(t.id)"
          ><template v-if="counts.has(t.id)"><b class="num">{{ countedParts(counts.get(t.id) ?? 0, TEXTS)[0] }}</b> {{ countedParts(counts.get(t.id) ?? 0, TEXTS)[1] }}</template></span>
        </div>
        <ul
          v-if="t.under.length"
          class="under"
        >
          <li
            v-for="u in t.under.slice(0, first)"
            :key="u.id"
          >
            <a
              class="cut-end"
              :href="`#/subjects/${u.id}`"
              data-robotframework-id="subjects-card-under"
              :data-id="u.id"
              @click.prevent="emit('open', u.id)"
            >{{ u.title }}</a>
          </li>
          <li
            v-if="t.under.length > first"
            class="muted num more"
            aria-hidden="true"
          >
            +{{ num(t.under.length - first) }}
          </li>
        </ul>
      </div>
    </li>
  </ul>
</template>

<style scoped>
.cards {
  list-style: none;
  margin: 0;
  padding: 0;
  columns: 19rem;
  column-gap: 1rem;
}
/* room under each, not a margin: that of a card at a column's end came over the first of the next */
.place {
  break-inside: avoid;
  padding-bottom: 1rem;
}
.topic {
  position: relative;
  padding: 0.9rem 1rem 1rem;
}
.topic:hover {
  border-color: var(--accent);
}
.name {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
.sign {
  flex: none;
  display: grid;
  place-items: center;
  width: 2.4rem;
  height: 2.4rem;
  border-radius: 0.7rem;
  background: var(--accent-soft);
  color: var(--accent);
}
.sign .pi {
  font-size: 1.15rem;
}
h3 {
  flex: 1;
  min-width: 0;
  font-family: var(--text-font);
  font-size: 1.3rem;
  line-height: 1.5;
}
.whole {
  color: var(--text);
}
/* the card is the link's: a click anywhere on it but on a topic under it */
.whole::after {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: var(--radius);
}
.topic:hover .whole {
  color: var(--accent);
  text-decoration: none;
}
.whole:focus-visible {
  outline: none;
}
.whole:focus-visible::after {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.count {
  flex: none;
  font-size: 0.9rem;
  opacity: 0;
}
.count.known {
  opacity: 1;
}
.under {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  list-style: none;
  margin: 0.7rem 0 0;
  padding: 0;
}
.under li {
  max-width: 100%;
}
.under a {
  position: relative;
  display: block;
  padding: 0.12rem 0.7rem;
  border-radius: 1rem;
  background: var(--surface-2);
  color: var(--text-2);
  font-family: var(--text-font);
  font-size: 1rem;
}
.under a:hover {
  background: var(--accent-soft);
  color: var(--accent);
  text-decoration: none;
}
.more {
  padding-inline: 0.3rem;
  font-size: 0.9rem;
}
@media (prefers-reduced-motion: no-preference) {
  .topic,
  .under a {
    transition:
      border-color 0.15s,
      background 0.15s,
      color 0.15s;
  }
  .count {
    transition: opacity 0.2s;
  }
}
</style>
