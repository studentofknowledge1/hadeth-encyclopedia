<script setup lang="ts">
// A modal dialog: the platform's <dialog> opened with showModal (the page behind it inert, the focus kept inside,
// Escape closes it). Its content is built when it opens and dropped when it closes.
import { ref, watch } from "vue";

defineProps<{ header: string; width?: string }>();
const visible = defineModel<boolean>("visible", { required: true });
const el = ref<HTMLDialogElement | null>(null);

// after the content is drawn, so showModal finds its autofocus field
watch(
  [visible, el],
  ([open, d]) => {
    if (d === null) return;
    if (open && !d.open) d.showModal();
    else if (!open && d.open) d.close();
  },
  { flush: "post", immediate: true },
);
</script>

<template>
  <dialog
    ref="el"
    class="modal"
    dir="rtl"
    :aria-label="header"
    :style="width ? { width } : undefined"
    @close="visible = false"
  >
    <template v-if="visible">
      <header class="modal-head">
        <h3>{{ header }}</h3>
        <button
          type="button"
          class="btn btn-icon btn-secondary btn-text"
          aria-label="إغلاق"
          title="إغلاق"
          @click="visible = false"
        >
          <i class="pi pi-times" />
        </button>
      </header>
      <slot />
    </template>
  </dialog>
</template>

<style scoped>
.modal {
  max-width: calc(100vw - 2rem);
  max-height: calc(100vh - 3rem);
  padding: 1rem 1.25rem 1.25rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
.modal::backdrop {
  background: rgb(0 0 0 / 40%);
}
.modal-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  margin-bottom: 0.75rem;
}
.modal-head h3 {
  margin: 0;
  font-size: 1.15rem;
}
</style>
