<script setup lang="ts">
// «متن مجمع» with its references (compound.ts): each addition in brackets with its number, quieter than the words it is
// added to, so that the text is read through; a number opens the addition's sources beside it. Under the text the
// narration it begins from, and all the additions with their sources: a copy of the text takes them along.
import { computed, nextTick, onBeforeUnmount, ref } from "vue";
import { type Addition, compoundText } from "../compound";
import { ar } from "../prefs";
import { PAGE_SIZE } from "../pager";
import { closeOnScroll, showBeside } from "../popover";
import ListPager from "./ListPager.vue";
import SourceBooks from "./SourceBooks.vue";

const props = defineProps<{ content: string }>();
const text = computed(() => compoundText(props.content));

const page = ref(1);
const listed = computed(() => text.value.additions.slice((page.value - 1) * PAGE_SIZE, page.value * PAGE_SIZE));

const pop = ref<HTMLElement | null>(null);
const shown = ref<Addition | null>(null);
let stopScroll: (() => void) | null = null;
function toggled(e: Event): void {
  stopScroll?.();
  stopScroll = (e as ToggleEvent).newState === "open" && pop.value ? closeOnScroll(pop.value) : null;
}
onBeforeUnmount(() => stopScroll?.());
async function openSources(a: Addition, e: Event): Promise<void> {
  const target = e.currentTarget as HTMLElement;
  shown.value = a;
  await nextTick();
  if (pop.value) showBeside(pop.value, target);
}
</script>

<template>
  <div
    class="text"
    dir="rtl"
    data-digits="book"
    data-robotframework-id="compound-text"
  >
    <template
      v-for="(p, i) in text.parts"
      :key="i"
    >
      <span
        v-if="typeof p === 'string'"
        v-text="p"
      />
      <span
        v-else
        class="addition"
        data-robotframework-id="compound-addition"
      ><span class="br">[</span>{{ p.text }}{{ " " }}<span
        class="at"
        role="button"
        tabindex="0"
        data-digits="app"
        :aria-label="`مصادر الزيادة ${ar(p.number)}`"
        :data-robotframework-id="`compound-number-${p.number}`"
        @click="openSources(p, $event)"
        @keydown.enter.prevent="openSources(p, $event)"
        @keydown.space.prevent="openSources(p, $event)"
      >({{ ar(p.number) }})</span><span class="br">]</span>{{ " " }}</span>
    </template>
  </div>
  <p
    v-if="text.note"
    class="muted same"
    data-robotframework-id="compound-note"
  >
    {{ text.note }}
  </p>
  <div
    ref="pop"
    popover="auto"
    class="term-pop"
    dir="rtl"
    data-robotframework-id="compound-popover"
    @toggle="toggled"
  >
    <div
      v-if="shown"
      class="term-body"
    >
      <strong data-digits="book">{{ shown.text }}</strong>
      <SourceBooks :books="shown.books" />
    </div>
  </div>
  <template v-if="text.base.length">
    <h4 class="sub">
      الرواية الأصلية
    </h4>
    <div data-robotframework-id="compound-base">
      <SourceBooks :books="text.base" />
    </div>
  </template>
  <template v-if="text.additions.length">
    <h4 class="sub">
      الزوائد
    </h4>
    <ol
      class="sources"
      data-robotframework-id="compound-sources"
    >
      <li
        v-for="a in listed"
        :key="a.number"
        :data-number="a.number"
        data-robotframework-id="compound-sources-of"
      >
        <span class="no">({{ ar(a.number) }})</span>
        <span><SourceBooks :books="a.books" /></span>
      </li>
    </ol>
    <ListPager
      :page="page"
      :total="text.additions.length"
      label="صفحات الزوائد"
      data-robotframework-id="compound-pager"
      @update:page="(p: number) => (page = p)"
    />
  </template>
</template>

<style scoped>
.addition {
  color: var(--text-2);
}
.at {
  font-family: var(--ui-font);
  font-size: 0.6em;
  line-height: 0;
  vertical-align: super;
  margin-inline-start: 0.15em;
  color: var(--accent);
  cursor: pointer;
}
.at:hover {
  background: var(--accent-soft);
  border-radius: 4px;
}
.same {
  margin: 0.4rem 0 0;
}
.sub {
  font-size: 0.95rem;
  color: var(--muted);
  margin: 1rem 0 0.25rem;
}
.sources {
  list-style: none;
  margin: 0;
  padding: 0;
}
.sources li {
  display: flex;
  gap: 0.6rem;
  padding: 0.3rem 0;
  border-bottom: 1px solid var(--border);
}
.sources li:last-child {
  border-bottom: 0;
}
.no {
  min-width: 2.2rem;
  color: var(--accent);
  font-size: 0.88rem;
  line-height: 1.8;
}
</style>
