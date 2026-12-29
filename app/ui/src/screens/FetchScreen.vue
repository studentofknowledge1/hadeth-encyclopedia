<script setup lang="ts">
// The first screen on Android (phone.ts): the data, which is not in the package, is fetched once, on the network the person
// chooses, by the system's own download service; or taken from a file they have. What it needs of the disk is said before.
import { computed, ref } from "vue";
import { messageOf } from "../api";
import { DATA } from "../outside";
import { type Fetch, fetchData } from "../phone";
import { ar, room } from "../prefs";

const props = defineProps<{ fetch: Fetch }>();

const NAME = "talib-data-1.tar.zst";

const wifiOnly = ref(true);
const refused = ref("");
const short = computed(() => props.fetch.free < props.fetch.needed);
const going = computed(() => props.fetch.state === "running" || props.fetch.state === "waiting");
const percent = computed(() => (props.fetch.total > 0 ? Math.floor((props.fetch.done * 100) / props.fetch.total) : 0));
const why = computed(() => {
  if (props.fetch.why === "room") return "امتلأ القرص.";
  if (props.fetch.why === "gone") return "حُذف الملف قبل أن يكتمل.";
  return props.fetch.why ? `(${props.fetch.why})` : "";
});

async function ask(what: "start" | "stop" | "choose", metered = false): Promise<void> {
  refused.value = "";
  try {
    await fetchData(what, metered);
  } catch (e) {
    refused.value = messageOf(e);
  }
}
</script>

<template>
  <section
    class="fetch card"
    data-robotframework-id="fetch-screen"
  >
    <i class="pi pi-book" />
    <h2 data-robotframework-id="greeting">
      السلام عليكم ورحمة الله
    </h2>
    <p class="app-name">
      موسوعة طالب الحديث
    </p>
    <template v-if="going">
      <p data-robotframework-id="fetch-state">
        <template v-if="fetch.why === 'copy'">
          يُنسخ الملف. أبقِ البرنامج مفتوحًا حتى ينتهي.
        </template>
        <template v-else-if="fetch.state === 'running'">
          يُنزَّل محتوى الموسوعة. لك أن تترك البرنامج، فالتنزيل يستمر.
        </template>
        <template v-else-if="fetch.why === 'wifi'">
          ينتظر التنزيل شبكة <bdi dir="ltr">Wi-Fi</bdi>، ويبدأ وحده حين تتصل بها.
        </template>
        <template v-else>
          ينتظر التنزيل الشبكة، ويستمر وحده حين تعود.
        </template>
      </p>
      <div
        class="progress"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-valuenow="percent"
        data-robotframework-id="fetch-progress"
      >
        <div
          class="done"
          :style="{ width: percent + '%' }"
        >
          {{ ar(percent) }}٪
        </div>
      </div>
      <p class="muted">
        {{ room(fetch.done, "down") }} من {{ room(fetch.total, "up") }}
      </p>
      <div class="do">
        <button
          v-if="fetch.why === 'wifi'"
          type="button"
          class="btn btn-secondary"
          data-robotframework-id="fetch-metered"
          @click="ask('start', true)"
        >
          نزّل على أي شبكة
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-text"
          data-robotframework-id="fetch-stop"
          @click="ask('stop')"
        >
          {{ fetch.why === 'copy' ? 'إلغاء النسخ' : 'إلغاء التنزيل' }}
        </button>
      </div>
    </template>
    <template v-else>
      <p
        v-if="fetch.state === 'failed'"
        class="bad"
        data-robotframework-id="fetch-failed"
      >
        تعذّر تنزيل المحتوى. {{ why }}
      </p>
      <p>
        يُنزَّل محتوى الموسوعة مرة واحدة، وبعده يعمل البرنامج بلا شبكة.
      </p>
      <p :class="short ? 'bad' : 'muted'">
        حجم التنزيل {{ room(fetch.total, "up") }}، ويحتاج تجهيزه إلى {{ room(fetch.needed, "up") }} خالية، والمتاح
        {{ room(fetch.free, "down") }}.<template v-if="short">
          أفرغ مساحة، ثم أعد المحاولة.
        </template>
      </p>
      <label class="wifi">
        <input
          v-model="wifiOnly"
          type="checkbox"
          data-robotframework-id="fetch-wifi"
        >
        التنزيل على شبكة <bdi dir="ltr">Wi-Fi</bdi> فقط
      </label>
      <div class="do">
        <button
          type="button"
          class="btn"
          :disabled="short"
          data-robotframework-id="fetch-start"
          @click="ask('start', !wifiOnly)"
        >
          <i class="pi pi-download" />
          نزّل المحتوى
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-text"
          :disabled="short"
          data-robotframework-id="fetch-choose"
          @click="ask('choose')"
        >
          عندي الملف
        </button>
      </div>
      <p class="muted small">
        الملف <bdi dir="ltr">{{ NAME }}</bdi> في صفحة <a
          :href="DATA"
          draggable="false"
        >البيانات</a>، لمن أراد تنزيله من جهاز آخر.
      </p>
    </template>
    <p
      v-if="refused"
      class="bad"
    >
      {{ refused }}
    </p>
  </section>
</template>

<style scoped>
.fetch {
  max-width: 34rem;
  margin: 1.5rem auto;
  padding: 1.5rem;
  text-align: center;
  overflow: auto;
}
.fetch > .pi {
  font-size: 2.4rem;
  color: var(--accent);
}
.app-name {
  margin: 0.4rem 0 1.2rem;
  font-size: 1.2rem;
  font-weight: 600;
}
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
}
.wifi {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem;
}
.do {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.6rem;
  margin: 0.8rem 0;
}
.small {
  font-size: 0.85rem;
}
.bad {
  color: var(--bad);
}
@media (max-width: 38rem) {
  .fetch {
    margin: 1.5rem 1rem;
  }
}
</style>
