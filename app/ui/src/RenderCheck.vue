<script setup lang="ts">
import { contentSamples, matnSamples, outsideCp1256 } from "./samples";
</script>

<template>
  <section
    data-robotframework-id="render-check-page"
    class="render-check"
  >
    <h2>Arabic rendering check</h2>
    <h3>Matn</h3>
    <p
      v-for="(s, i) in matnSamples"
      :key="'m' + i"
      :data-robotframework-id="'render-check-matn-' + i"
    >
      {{ s }}
    </p>
    <h3>Content</h3>
    <p
      v-for="(s, i) in contentSamples"
      :key="'c' + i"
      :data-robotframework-id="'render-check-content-' + i"
    >
      {{ s }}
    </p>
    <h3>Outside CP-1256</h3>
    <p data-robotframework-id="render-check-special">
      {{ outsideCp1256 }}
    </p>
  </section>
</template>

<style scoped>
.render-check p {
  line-height: 2.4;
  font-size: 1.4rem;
}
</style>
