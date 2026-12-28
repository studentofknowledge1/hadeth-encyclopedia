<script setup lang="ts">
// A button with a small menu of what it can do, each choice a label and a line under it: «انسخ» of a hadith
// (CopyMenu.vue), «انسخ أو اطبع» of a category (CategorySheet.vue). Two clicks, or Enter twice: the menu opens with the
// first choice under the keyboard, the arrows go along them, and it closes as one is taken; the button says what was done
// (`said`) while it is given. Without choices the button does its one thing at once.
import { nextTick, onBeforeUnmount, ref } from "vue";
import { closeOnScroll, showBeside } from "../popover";

export interface Choice {
  what: string;
  label: string;
  says: string;
  off?: boolean;
}

const props = withDefaults(defineProps<{
  choices: Choice[];
  /** the button's words and its icon, and what it does as a hint */
  label: string;
  icon?: string;
  title: string;
  /** what was done, for a moment in place of the words */
  said?: string;
  /** whether it was done */
  done?: boolean;
  disabled?: boolean;
  /** the start of its elements' test ids */
  ids: string;
}>(), { icon: "pi-copy", said: "", done: true, disabled: false });
const emit = defineEmits<{
  /** a choice taken; null for the button itself when there is none */
  choose: [what: string | null];
  /** the pointer or the keyboard came to the button: what the choices need can be read */
  reach: [];
}>();

const button = ref<HTMLElement | null>(null);
const menu = ref<HTMLElement | null>(null);
const open = ref(false);
let stopScroll: (() => void) | null = null;

const rows = (): HTMLElement[] => [...(menu.value?.querySelectorAll<HTMLElement>("[role=menuitem]:not(:disabled)") ?? [])];

async function press(): Promise<void> {
  if (props.choices.length === 0) return emit("choose", null);
  // a press on the button of an open menu closes it; the platform may have done so already (a click outside)
  if (open.value) return close(true);
  if (Date.now() - closed < 300) return;
  emit("reach");
  open.value = true;
  await nextTick();
  if (menu.value === null || button.value === null) return;
  showBeside(menu.value, button.value);
  stopScroll = closeOnScroll(menu.value);
  rows()[0]?.focus({ preventScroll: true });
}

/** The pointer and the keyboard have one place in the menu. */
function reach(e: PointerEvent): void {
  const item = e.currentTarget as HTMLElement;
  if (document.activeElement !== item) item.focus({ preventScroll: true });
}

function close(back = false): void {
  if (!open.value) return;
  open.value = false;
  stopScroll?.();
  stopScroll = null;
  if (back) button.value?.focus({ preventScroll: true });
}
onBeforeUnmount(() => stopScroll?.());

function choose(what: string): void {
  close(true);
  emit("choose", what);
}

/** The platform closed it: a click outside, a scroll under it. */
let closed = 0;
function toggled(e: Event): void {
  if ((e as ToggleEvent).newState !== "closed" || !open.value) return;
  closed = Date.now();
  close();
}

function key(e: KeyboardEvent): void {
  const list = rows();
  const at = list.indexOf(document.activeElement as HTMLElement);
  if (e.key === "ArrowDown") list[(at + 1) % list.length]?.focus();
  else if (e.key === "ArrowUp") list[(at <= 0 ? list.length : at) - 1]?.focus();
  else if (e.key === "Home") list[0]?.focus();
  else if (e.key === "End") list[list.length - 1]?.focus();
  else if (e.key === "Escape") close(true);
  else if (e.key === "Tab") return close(true);
  else return;
  e.preventDefault();
  e.stopPropagation();
}
</script>

<template>
  <span class="copies">
    <button
      ref="button"
      type="button"
      class="btn btn-secondary btn-text copy"
      :aria-haspopup="choices.length === 0 ? undefined : 'menu'"
      :aria-expanded="choices.length === 0 ? undefined : open"
      :title="open ? undefined : title"
      :disabled="disabled"
      :data-robotframework-id="ids"
      @pointerenter="emit('reach')"
      @focus="emit('reach')"
      @click="press"
    >
      <i :class="['pi', said === '' ? icon : done ? 'pi-check' : 'pi-times']" />
      <span
        :role="said === '' ? undefined : 'status'"
        :data-robotframework-id="`${ids}-said`"
      >{{ said === "" ? label : said }}</span>
      <i
        v-if="choices.length > 0 && said === ''"
        class="pi pi-angle-down more"
      />
    </button>
    <div
      v-if="open"
      ref="menu"
      popover="auto"
      class="copy-menu"
      role="menu"
      :aria-label="label"
      dir="rtl"
      :data-robotframework-id="`${ids}-menu`"
      @toggle="toggled"
      @keydown="key"
    >
      <button
        v-for="c in choices"
        :key="c.what"
        type="button"
        role="menuitem"
        :disabled="c.off"
        :data-robotframework-id="`${ids}-${c.what}`"
        @pointermove="reach"
        @click="choose(c.what)"
      >
        <span class="label">{{ c.label }}</span>
        <span class="says">{{ c.says }}</span>
      </button>
    </div>
  </span>
</template>

<style scoped>
.copies {
  display: inline-flex;
}
.copy {
  gap: 0.35rem;
  padding-inline: 0.6rem;
}
.more {
  font-size: 0.7rem;
}
.copy-menu {
  position: fixed;
  inset: auto;
  margin: 0;
  min-width: 15rem;
  max-width: min(24rem, calc(100vw - 12px));
  padding: 0.3rem;
  overflow-y: auto;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  color: var(--text);
  box-shadow: var(--shadow);
}
.copy-menu button {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  width: 100%;
  padding: 0.4rem 0.7rem;
  border: 0;
  border-radius: 5px;
  background: none;
  color: inherit;
  font: inherit;
  text-align: start;
  cursor: pointer;
}
.copy-menu button:focus {
  background: var(--accent-soft);
  outline: none;
}
.copy-menu button:disabled {
  cursor: default;
}
.copy-menu button:disabled .label {
  color: var(--muted);
}
.says {
  font-size: 0.82rem;
  color: var(--muted);
}
</style>
