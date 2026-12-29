<script setup lang="ts">
// The first start: the shipped data is unpacked and its indexes built, with a progress bar per step. The same build
// runs again when the built data is found damaged (`integrity`), with its notice.
import { computed } from "vue";
import type { Schemas } from "../api";

type Setup = Schemas["Setup"];
import { ar, room } from "../prefs";
import { UNVERIFIABLE } from "../store";

const props = defineProps<{ setup: Setup; integrity?: Schemas["Integrity"] | null }>();
const emit = defineEmits<{ retry: [] }>();

const STEPS: { key: NonNullable<Setup["step"]>; label: string }[] = [
  { key: "content", label: "فك ضغط المحتوى" },
  { key: "indexes", label: "بناء الفهارس" },
  { key: "search", label: "تجهيز فهرس البحث" },
  { key: "check", label: "التحقق من البيانات" },
];

const current = computed(() => STEPS.findIndex((s) => s.key === props.setup.step));
const percent = computed(() =>
  props.setup.total > 0 ? Math.floor((props.setup.done * 100) / props.setup.total) : 0,
);
</script>

<template>
  <section
    class="setup card"
    data-robotframework-id="setup-screen"
  >
    <i class="pi pi-book" />
    <h2 data-robotframework-id="greeting">
      السلام عليكم ورحمة الله
    </h2>
    <p
      class="app-name"
      data-robotframework-id="greeting-app"
    >
      موسوعة طالب الحديث
    </p>
    <p
      v-if="integrity?.state === 'rebuilding' || integrity?.state === 'mismatch'"
      class="bad"
      data-robotframework-id="setup-damaged"
    >
      البيانات تالفة، جارٍ إعادة تجهيزها
    </p>
    <p
      v-else-if="integrity?.state === 'unverifiable'"
      class="bad"
      data-robotframework-id="setup-unverifiable"
    >
      {{ UNVERIFIABLE }}
    </p>
    <p
      v-else
      class="muted"
    >
      يُجهَّز المحتوى في التشغيل الأول فقط، وبعده يُفتح البرنامج فورًا.
    </p>
    <ol class="steps">
      <li
        v-for="(s, i) in STEPS"
        :key="s.key"
        :class="{ done: i < current || setup.state === 'done', now: i === current && setup.state === 'building' }"
        :data-robotframework-id="'setup-step-' + s.key"
      >
        <i :class="['pi', i < current || setup.state === 'done' ? 'pi-check' : i === current ? (setup.state === 'error' ? 'pi-times-circle' : 'pi-spin pi-spinner') : 'pi-circle']" />
        {{ s.label }}
      </li>
    </ol>
    <div
      v-if="setup.state === 'building'"
      class="progress"
      role="progressbar"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-valuenow="percent"
      data-robotframework-id="setup-progress"
    >
      <div
        class="done"
        :style="{ width: percent + '%' }"
      >
        {{ ar(percent) }}٪
      </div>
    </div>
    <p
      v-if="setup.state === 'error' && setup.room"
      class="bad"
      data-robotframework-id="setup-room"
    >
      لا تكفي المساحة الخالية على القرص: يحتاج تجهيز المحتوى إلى {{ room(setup.room.needed, "up") }}، والمتاح {{ room(setup.room.free, "down") }}.
    </p>
    <p
      v-else-if="setup.state === 'error'"
      class="bad"
      data-robotframework-id="setup-error"
    >
      تعذّر تجهيز المحتوى: <bdi dir="ltr">{{ setup.error }}</bdi>
    </p>
    <template v-if="setup.state === 'error'">
      <p
        v-if="setup.room"
        class="muted"
      >
        أفرغ مساحة على القرص، ثم أعد المحاولة.
      </p>
      <p
        v-else
        class="muted"
      >
        قد يكون السبب نقص المساحة الخالية على القرص. تحقّق منها، ثم أعد المحاولة.
      </p>
      <button
        type="button"
        class="btn"
        data-robotframework-id="setup-retry"
        @click="emit('retry')"
      >
        إعادة المحاولة
      </button>
    </template>
  </section>
</template>

<style scoped>
.progress {
  height: 1.5rem;
  border-radius: 6px;
  background: var(--surface-2);
  overflow: hidden;
}
.progress .done {
  height: 100%;
  min-width: 2.5rem;
  background: var(--accent);
  color: var(--accent-text);
  font-size: 0.8rem;
  line-height: 1.5rem;
  text-align: center;
  transition: width 0.3s;
}
.setup {
  max-width: 34rem;
  margin: 3rem auto;
  padding: 2rem 2.4rem;
  text-align: center;
}
.setup > .pi {
  font-size: 2.4rem;
  color: var(--accent, var(--good));
}
.app-name {
  margin: 0.4rem 0 1.2rem;
  font-size: 1.2rem;
  font-weight: 600;
}
.steps {
  list-style: none;
  padding: 0;
  margin: 1.4rem 0;
  text-align: start;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.steps li {
  color: var(--muted);
}
.steps li.now {
  color: inherit;
  font-weight: 600;
}
.steps li.done .pi {
  color: var(--good);
}
.steps li .pi-times-circle {
  color: var(--bad);
}
.bad {
  color: var(--bad);
  margin-top: 1rem;
}
@media (max-width: 38rem) {
  .setup {
    margin: 1.5rem 1rem;
  }
}
</style>
