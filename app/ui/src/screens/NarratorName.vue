<script setup lang="ts">
// A narrator's or a scholar's name: a link to his entry with the dot of his grade, as in a book's text (PieceText.vue),
// his card on hover (../narratorCard.ts). `speaker`: a scholar whose words follow his name has no dot, which would read
// as his verdict on the hadith or the man; his grade is in the card. A screen that keeps the one opened last
// (listState.ts) takes the click (`open`); else his entry opens as any link does. A scholar with no record of ours: the
// name alone. What follows the name in the link goes in the slot.
import { computed } from "vue";
import { gradeOfNarrator, noRecord } from "../grade";
import { open } from "../router";
import GradeDot from "./GradeDot.vue";

const props = defineProps<{ id: number | null | undefined; name: string; speaker?: boolean; onOpen?: (id: number) => void }>();
/** Asked for a speaker too: whether he has a record is known by it. */
const grade = computed(() => (props.id ? gradeOfNarrator(props.id) : undefined));

function go(id: number): void {
  if (props.onOpen) props.onOpen(id);
  else open(`/narrator/${id}`);
}
</script>

<template>
  <a
    v-if="id && !noRecord(id)"
    :href="`#/narrator/${id}`"
    @click.prevent="go(id)"
  ><GradeDot
    v-if="grade && !speaker"
    :verdict="grade"
    class="who-dot"
  />{{ name }}<slot /></a>
  <span v-else>{{ name }}<slot /></span>
</template>
