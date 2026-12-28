<script setup lang="ts">
// «انسخ» of a hadith, one button for the three things a person takes from it: the hadith whole,
// its matn alone, its takhreej. It is in the reader's header, over «التخريج» of the services and on the tree of the
// texts; `first` is the choice that comes first where it is what the person looks at. Two clicks, or Enter twice: the
// menu opens with the first choice under the keyboard, the arrows go along them, and it closes as one is taken; the
// button says what was copied for a moment. The takhreej is read as the button is reached, so that it is there at the
// click. A text that is no hadith has nothing to choose from: the button copies it at once.
import { computed, onBeforeUnmount, ref, shallowRef, watch } from "vue";
import { citedMatn, citedText, NO_MATN, takhreejText, toClipboard, withRulings, type Cited } from "../copy";
import { counted } from "../counted";
import { soundnessOf } from "../soundness";
import { takhreejOf, type Narration } from "../takhreej";
import ChoiceMenu, { type Choice } from "./ChoiceMenu.vue";

type What = "text" | "matn" | "takhreej";

const props = withDefaults(defineProps<{
  /** the text, with what its reference is made of; null while it is read */
  cited: Cited | null;
  /** its node when it is a hadith */
  hadith: number | null;
  /** its opening words, which the takhreej is headed with */
  opening?: string | null;
  first?: What;
  /** the start of its elements' test ids */
  ids: string;
}>(), { opening: null, first: "text" });

const all = shallowRef<Narration[] | null>(null);
/** Reads the takhreej of the hadith and what is said of its soundness, unless they are there. */
async function read(): Promise<Narration[] | null> {
  const id = props.hadith;
  if (id === null) return null;
  void soundnessOf(id);
  try {
    const found = await takhreejOf(id);
    if (props.hadith === id) all.value = found;
    return found;
  } catch {
    return null;
  }
}
watch(() => props.hadith, () => (all.value = null));

const matn = computed(() => (props.cited === null ? null : citedMatn(props.cited)));
const NARRATIONS = ["رواية واحدة", "روايتان", "روايات", "رواية"] as const;

const choices = computed<Choice[]>(() => {
  if (props.hadith === null) return [];
  const list: Choice[] = [
    { what: "text", label: "الحديث كاملًا", says: "السند والمتن، مع مرجعه" },
    matn.value === null
      ? { what: "matn", label: "المتن وحده", says: NO_MATN, off: true }
      : { what: "matn", label: "المتن وحده", says: "بلا سند، مع مرجعه" },
    {
      what: "takhreej",
      label: "التخريج",
      says: `${all.value === null ? "" : `${counted(all.value.length, NARRATIONS)}: `}المؤلف والكتاب، والجزء والصفحة، ورقم الحديث`,
    },
  ];
  return [...list.filter((c) => c.what === props.first), ...list.filter((c) => c.what !== props.first)];
});

const SAID: Record<What, string> = { text: "نُسخ الحديث", matn: "نُسخ المتن", takhreej: "نُسخ التخريج" };
const said = ref("");
let saidFor: ReturnType<typeof setTimeout> | undefined;
watch(() => props.cited, () => (said.value = ""));
onBeforeUnmount(() => clearTimeout(saidFor));

async function textOf(what: What): Promise<string | null> {
  if (what === "takhreej") {
    const found = all.value ?? (await read());
    return found === null || props.hadith === null ? null : takhreejText(found, props.hadith, props.opening);
  }
  if (props.cited === null) return null;
  const text = what === "matn" ? matn.value : citedText(props.cited);
  return text === null || props.hadith === null ? text : withRulings(text, await soundnessOf(props.hadith));
}

const done = ref(true);
async function copy(what: What): Promise<void> {
  const whole = props.hadith === null;
  const text = await textOf(what);
  done.value = text !== null && (await toClipboard(text));
  said.value = done.value ? (whole ? "نُسخ النص" : SAID[what]) : "تعذّر النسخ";
  clearTimeout(saidFor);
  saidFor = setTimeout(() => (said.value = ""), 1800);
}
</script>

<template>
  <ChoiceMenu
    :choices="choices"
    label="انسخ"
    :title="hadith === null ? 'انسخ النص كله مع مرجعه' : 'انسخ الحديث كاملًا، أو متنه وحده، أو تخريجه'"
    :said="said"
    :done="done"
    :disabled="cited === null"
    :ids="ids"
    @reach="read"
    @choose="(what) => copy((what ?? 'text') as What)"
  />
</template>
