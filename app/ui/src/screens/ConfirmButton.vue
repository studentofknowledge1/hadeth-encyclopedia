<script setup lang="ts">
import { onBeforeUnmount, ref } from "vue";

/** A button for what cannot be undone: the first click asks, the second (within a few seconds) does it. */
defineProps<{ title: string; icon?: string }>();
const emit = defineEmits<{ confirm: [] }>();
const asking = ref(false);
let timer: ReturnType<typeof setTimeout> | undefined;

function click(): void {
  if (asking.value) {
    asking.value = false;
    clearTimeout(timer);
    emit("confirm");
    return;
  }
  asking.value = true;
  timer = setTimeout(() => (asking.value = false), 4000);
}

onBeforeUnmount(() => clearTimeout(timer));
</script>

<template>
  <button
    type="button"
    class="btn btn-danger btn-small"
    :class="{ 'btn-text': !asking, 'btn-icon': !asking }"
    :aria-label="asking ? 'تأكيد: ' + title : title"
    :title="asking ? 'اضغط مرة ثانية للتأكيد' : title"
    @click="click"
  >
    <template v-if="asking">
      اضغط للتأكيد
    </template>
    <i
      v-else
      :class="icon ?? 'pi pi-trash'"
    />
  </button>
</template>
