<script setup lang="ts">
// The menu of the right click (or the menu key), in Arabic, instead of the webview's own, which is in English.
// It is there where it is of use: a text selected (نسخ), a box typed in (قص، نسخ، لصق، تحديد الكل), a
// word of a book's text (معناها في المعجم, also for a word the text does not mark, or that the lexicon does not have it);
// elsewhere the right click shows nothing. The keys do the same without it, and are said beside each choice.
// On Android a long press is the right click, and the system's own bar over the words selected copies and pastes: the menu
// has only the word's meaning, under them.
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { ANDROID } from "../api";
import { toClipboard } from "../copy";
import { named } from "../keys";
import { latest } from "../latest";
import { app } from "../store";
import { selectedText } from "../text";
import { GHARIB, meaning } from "../vocabulary";
import { type AskedWord, wordAt } from "../wordAt";

type Field = HTMLInputElement | HTMLTextAreaElement;
interface Choice {
  id: string;
  label: string;
  keys?: string;
  off?: boolean;
  run: () => void | Promise<void>;
}

/** The boxes a text is typed in: not a slider, a checkbox or a list. */
const TYPED = new Set(["text", "search", "url", "tel", "password"]);
const fieldOf = (el: Element | null): Field | null =>
  el instanceof HTMLTextAreaElement || (el instanceof HTMLInputElement && TYPED.has(el.type)) ? el : null;

const menu = reactive({ choices: [] as Choice[], x: 0, y: 0 });
const open = computed(() => menu.choices.length > 0);
/** Where the menu is drawn: in the dialog open, whose outside takes no click, else in the page. */
const host = ref<Element>(document.body);
const el = ref<HTMLElement | null>(null);
/** What had the keyboard before the menu, given back to it. */
let before: HTMLElement | null = null;

/** Where the box was selected (or its cursor) as the menu opened: what the choices work on. */
type Span = [from: number, to: number];

/** Writes over the span of a box as if typed: undone by Ctrl+Z, and heard by the screen. */
function type(f: Field, [from, to]: Span, text: string): void {
  f.focus();
  f.setSelectionRange(from, to);
  document.execCommand(text === "" ? "delete" : "insertText", false, text);
}

async function paste(f: Field, span: Span): Promise<void> {
  try {
    const text = await navigator.clipboard.readText();
    if (text !== "") type(f, span, text);
  } catch {
    app.error = `تعذّر اللصق من القائمة. استعمل ${named("Ctrl+V")}.`;
  }
}

function ofField(f: Field): Choice[] {
  const span: Span = [f.selectionStart ?? 0, f.selectionEnd ?? 0];
  const selected = f.value.slice(...span);
  const fixed = f.readOnly || f.disabled;
  return [
    {
      id: "cut", label: "قص", keys: named("Ctrl+X"), off: fixed || selected === "",
      run: async () => {
        if (await toClipboard(selected)) type(f, span, "");
      },
    },
    { id: "copy", label: "نسخ", keys: named("Ctrl+C"), off: selected === "", run: async () => void (await toClipboard(selected)) },
    { id: "paste", label: "لصق", keys: named("Ctrl+V"), off: fixed, run: () => paste(f, span) },
    {
      id: "all", label: "تحديد الكل", keys: named("Ctrl+A"), off: f.value === "",
      run: () => {
        f.focus();
        f.select();
      },
    },
  ];
}

/** The choices for a text selected, when the click is on it: its text as Ctrl+C copies it, taken now (the card it is
 *  in may close as the pointer leaves it). */
function ofSelection(target: Element): Choice[] {
  const sel = window.getSelection();
  if (sel === null || sel.isCollapsed || !sel.getRangeAt(0).intersectsNode(target)) return [];
  const text = selectedText(sel);
  if (text.trim() === "") return [];
  return [{ id: "copy", label: "نسخ", keys: named("Ctrl+C"), run: async () => void (await toClipboard(text)) }];
}

/** The meaning of the word under the pointer, asked of the lexicon before the menu shows; none where there is no word, or
 *  more than one is selected. */
async function ofWord(target: Element, e: MouseEvent): Promise<Choice[]> {
  const sel = window.getSelection();
  const at = wordAt(target, { x: e.clientX, y: e.clientY });
  if (at === null || (sel !== null && !sel.isCollapsed && /\S\s+\S/.test(sel.toString()))) return [];
  const label = "معناها في المعجم";
  const marked = target.closest<HTMLElement>(".term");
  if (marked) return marked.dataset.tag === GHARIB ? [{ id: "meaning", label, run: () => marked.click() }] : [];
  try {
    const read = await meaning(at.word);
    if (read === null) return [{ id: "meaning", label: `«${at.word}» ليست في معجم الغريب`, off: true, run: () => undefined }];
    const detail: AskedWord = { ...at, read };
    return [{ id: "meaning", label, run: () => void target.closest(".text")?.dispatchEvent(new CustomEvent("meaning", { detail })) }];
  } catch {
    return [];
  }
}

/** The room of the two handles that Android puts under the words selected. */
const HANDLES = 48;

/** The right clicks: one made while the lexicon is asked for another takes its place. */
const asks = latest();
async function show(e: MouseEvent): Promise<void> {
  if (!ANDROID) e.preventDefault();
  const target = e.target instanceof Element ? e.target : null;
  if (target === null || el.value?.contains(target)) return;
  const field = fieldOf(target);
  const ticket = asks();
  const choices = ANDROID ? [] : field ? ofField(field) : ofSelection(target);
  close(false);
  if (field === null) choices.push(...(await ofWord(target, e)));
  if (!ticket()) return;
  if (choices.length === 0) return;
  before = field ?? (document.activeElement instanceof HTMLElement ? document.activeElement : null);
  host.value = target.closest("dialog[open]") ?? document.body;
  menu.choices = choices;
  await nextTick();
  const m = el.value;
  if (m === null) return;
  // over the cards too, which are in the top layer
  m.showPopover?.();
  // its right edge at the pointer (the page is right to left), inside the window; under the box for the menu key
  const at = e.clientX === 0 && e.clientY === 0 ? target.getBoundingClientRect() : null;
  const box = m.getBoundingClientRect();
  menu.x = Math.max(4, Math.min((at?.right ?? e.clientX) - box.width, window.innerWidth - box.width - 4));
  menu.y = Math.max(4, Math.min(at?.bottom ?? e.clientY + (ANDROID ? HANDLES : 0), window.innerHeight - box.height - 4));
}

function close(back = true): void {
  if (!open.value) return;
  menu.choices = [];
  if (back) before?.focus({ preventScroll: true });
  before = null;
}

async function choose(c: Choice): Promise<void> {
  close();
  await c.run();
}

/** The arrows go along the choices, from none at first (the box keeps its cursor); Enter takes one, Escape closes. */
function key(e: KeyboardEvent): void {
  if (!open.value) return;
  const rows = [...(el.value?.querySelectorAll<HTMLElement>("button:not(:disabled)") ?? [])];
  const at = rows.indexOf(document.activeElement as HTMLElement);
  if (e.key === "ArrowDown") rows[(at + 1) % rows.length]?.focus();
  else if (e.key === "ArrowUp") rows[(at <= 0 ? rows.length : at) - 1]?.focus();
  else if (e.key === "Escape") close();
  else if ((e.key === "Enter" || e.key === " ") && at >= 0) return e.stopPropagation();
  // another key is the box's or the program's: the menu goes, the key does its work
  else return close();
  e.preventDefault();
  e.stopPropagation();
}

function outside(e: Event): void {
  if (open.value && !(e.target instanceof Node && el.value?.contains(e.target))) close(false);
}
const gone = (): void => close(false);

onMounted(() => {
  document.addEventListener("contextmenu", show);
  window.addEventListener("keydown", key, true);
  window.addEventListener("mousedown", outside, true);
  document.addEventListener("scroll", outside, true);
  window.addEventListener("blur", gone);
  window.addEventListener("resize", gone);
});
onBeforeUnmount(() => {
  document.removeEventListener("contextmenu", show);
  window.removeEventListener("keydown", key, true);
  window.removeEventListener("mousedown", outside, true);
  document.removeEventListener("scroll", outside, true);
  window.removeEventListener("blur", gone);
  window.removeEventListener("resize", gone);
});
</script>

<template>
  <Teleport :to="host">
    <div
      v-if="open"
      ref="el"
      popover="manual"
      class="ctx"
      role="menu"
      aria-label="قائمة النص"
      dir="rtl"
      data-robotframework-id="context-menu"
      :style="{ left: `${menu.x}px`, top: `${menu.y}px` }"
      @mousedown.prevent
    >
      <button
        v-for="c in menu.choices"
        :key="c.id"
        type="button"
        role="menuitem"
        :disabled="c.off"
        :data-robotframework-id="`context-menu-${c.id}`"
        @click="choose(c)"
      >
        <span>{{ c.label }}</span>
        <kbd v-if="c.keys">{{ c.keys }}</kbd>
      </button>
    </div>
  </Teleport>
</template>

<style scoped>
.ctx {
  position: fixed;
  inset: auto;
  margin: 0;
  min-width: 11rem;
  padding: 0.3rem;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  color: var(--text);
  box-shadow: var(--shadow);
}
button {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem;
  width: 100%;
  padding: 0.35rem 0.6rem;
  border: 0;
  border-radius: 5px;
  background: none;
  color: inherit;
  font: inherit;
  text-align: start;
  cursor: pointer;
}
button:hover:not(:disabled),
button:focus-visible {
  background: var(--accent-soft);
  outline: none;
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
kbd {
  direction: ltr;
  color: var(--muted);
  font: inherit;
  font-size: 0.8rem;
}
</style>
