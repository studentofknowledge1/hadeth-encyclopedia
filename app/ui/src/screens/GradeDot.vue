<script setup lang="ts">
// A narrator's grade as a coloured dot (its look in style.css, `.gdot`): white for a Companion (a dashed ring when
// his companionship is disputed), green thiqa, yellow saduq, orange saduq yahim or maqbul, grey majhul, red da'if,
// black matruk to kadhdhab, a grey dot with a question mark where Ibn Hajar gives no grade (drawn by the style, so
// that a text copied with its dots has no «?» in it).
import { computed } from "vue";
import { NO_VERDICT, type Verdict, verdictText } from "../grade";

const props = defineProps<{ verdict?: Verdict | null }>();
const v = computed(() => props.verdict ?? NO_VERDICT);
</script>

<template>
  <span
    class="gdot"
    :class="v.grade"
    role="img"
    :aria-label="verdictText(v)"
    :title="verdictText(v)"
    :data-grade="v.grade"
  />
</template>
