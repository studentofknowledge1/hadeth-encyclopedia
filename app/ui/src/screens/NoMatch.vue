<script setup lang="ts">
// What a filtered list says when the words typed in its filter match nothing: one wording for every list (a list
// emptied by its filter showed nothing at all, or the words meant for a list with nothing in it).
withDefaults(defineProps<{ query: string; tag?: string }>(), { tag: "p" });
</script>

<template>
  <component
    :is="tag"
    class="muted no-match"
    data-robotframework-id="no-match"
  >
    لا نتائج تطابق «{{ query.trim() }}».
  </component>
</template>

<style scoped>
.no-match {
  padding: 0.4rem 0.6rem;
}
</style>
