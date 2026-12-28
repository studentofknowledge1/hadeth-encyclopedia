<script setup lang="ts">
// The heading of a tier of the nearest search («بهذا اللفظ (١٣)»), above its first hit in a list of hits (tiers.ts).
import { num } from "../prefs";
import { TIER_LABELS, type TierRun } from "../tiers";

defineProps<{ run: TierRun }>();
</script>

<template>
  <h3
    class="tier"
    data-robotframework-id="search-tier"
    :data-tier="run.tier"
    :data-value="run.count"
  >
    {{ TIER_LABELS[run.tier] }} <span class="num muted">({{ num(run.count) }})</span>
  </h3>
</template>

<style scoped>
.tier {
  margin: 0.6rem 0.25rem 0.5rem;
  font-size: 1rem;
  color: var(--accent);
}
.tier .num {
  font-weight: 400;
}
</style>
