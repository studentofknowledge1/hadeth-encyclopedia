<script setup lang="ts">
// «انسخ أو اطبع» over the comments of a category: all its hadiths as one sheet (../sheet.ts), those of the pages not shown
// too. The sheet is drawn for the printer alone, outside the app's window, so that it goes on over as many pages as it needs.
import { nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import type { Schemas } from "../api";
import { toClipboardWhenRead } from "../copy";
import { PRINTED, printPage } from "../phone";
import { ar } from "../prefs";
import { sheetOf, sheetText, type SheetText } from "../sheet";
import { guarded } from "../store";
import ChoiceMenu from "./ChoiceMenu.vue";

const props = defineProps<{
  /** the category's name, the title of the sheet */
  title: string;
  /** its comments, in the order of the page */
  comments: Schemas["UserComment"][];
}>();

const CHOICES = [
  { what: "copy", label: "نسخ", says: "المتون بمراجعها وأحكام العلماء عليها وتعليقاتك" },
  { what: "print", label: "طباعة", says: "الورقة نفسها" },
];

const printed = ref<{ title: string; texts: SheetText[] } | null>(null);
const said = ref("");
const done = ref(true);
let saidFor: ReturnType<typeof setTimeout> | undefined;

async function take(what: string | null): Promise<void> {
  const title = props.title;
  const reading = guarded(() => sheetOf(props.comments));
  if (what === "print") {
    const texts = await reading;
    if (texts === undefined) return;
    printed.value = { title, texts };
    await nextTick();
    // the menu is off the screen before the system's window stops it
    await new Promise((drawn) => setTimeout(drawn, 50));
    printPage();
    return;
  }
  const copied = await toClipboardWhenRead(reading.then((texts) => (texts === undefined ? null : sheetText(title, texts))));
  if ((await reading) === undefined) return;
  done.value = copied;
  said.value = done.value ? "نُسخ" : "تعذّر النسخ";
  clearTimeout(saidFor);
  saidFor = setTimeout(() => (said.value = ""), 1800);
}

/** The sheet is gone once it is printed, or what is printed next would be it again. */
const printedNow = (): void => void (printed.value = null);
onMounted(() => window.addEventListener(PRINTED, printedNow));
onBeforeUnmount(() => {
  window.removeEventListener(PRINTED, printedNow);
  clearTimeout(saidFor);
});
</script>

<template>
  <ChoiceMenu
    :choices="CHOICES"
    label="انسخ أو اطبع"
    title="انسخ أحاديث هذا التصنيف كلها، أو اطبعها"
    :said="said"
    :done="done"
    ids="comments-sheet"
    @choose="take"
  />
  <Teleport to="body">
    <article
      v-if="printed"
      class="print-sheet"
      dir="rtl"
      data-robotframework-id="comments-sheet-printed"
    >
      <h1>{{ printed.title }}</h1>
      <ol>
        <li
          v-for="(t, i) in printed.texts"
          :key="i"
        >
          <p class="text">
            <span class="num">{{ ar(i + 1) }}.</span> {{ t.text }}
          </p>
          <p>{{ t.reference }}</p>
          <p
            v-for="(r, j) in t.rulings"
            :key="j"
          >
            {{ r }}
          </p>
          <p
            v-if="t.comment"
            class="comment"
          >
            التعليق: {{ t.comment }}
          </p>
        </li>
      </ol>
    </article>
  </Teleport>
</template>
