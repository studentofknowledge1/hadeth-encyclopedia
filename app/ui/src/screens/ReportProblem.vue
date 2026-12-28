<script setup lang="ts">
// «بلّغ عن مشكلة»: a report to send with a description of what was seen: the page the person is on, and the trail of the
// last content calls (GET /v1/trail), read when it is copied, so it is the latest. Shown over any page from the top bar
// (App.vue), and in the settings. The program sends nothing: a button opens the page of the reports in the system's browser.
// `mail` adds the developer's address, which the settings have below. `ids` makes the robot ids: <ids>-note, <ids>-page, <ids>-address, <ids>-copy, <ids>-open, <ids>-developer, <ids>-text.
import { computed, ref } from "vue";
import { get } from "../api";
import { toClipboardWhenRead } from "../copy";
import { ISSUES } from "../outside";
import { ar } from "../prefs";
import { parseHash } from "../router";
import { routeTitle } from "../sections";
import { guarded } from "../store";
import { activePath, activeTab, givenTitle } from "../tabs";
import { trailText } from "../trail";
import DeveloperMail from "./DeveloperMail.vue";

defineProps<{ ids: string; mail?: boolean }>();

const TRAIL_LEN = 100;
/** The page, as its tab names it. */
const page = computed(() => givenTitle(activeTab()) ?? routeTitle(parseHash(activePath())));
/** The section read in it (a hadith's service, a narrator's tab), as its button says it. */
const section = (): string | null =>
  document.querySelector('#tab-panel [role="tab"][aria-selected="true"]')?.firstChild?.textContent?.trim() || null;

const trail = ref<string | null>(null);
const copied = ref(false);
let copiedFor: ReturnType<typeof setTimeout> | undefined;
async function copyTrail(): Promise<void> {
  const seen = { path: activePath(), title: page.value, section: section() };
  const text = guarded(() => get("/v1/trail")).then((t) => (t === undefined ? null : (trail.value = trailText(t, seen))));
  if (!(await toClipboardWhenRead(text))) return;
  copied.value = true;
  clearTimeout(copiedFor);
  copiedFor = setTimeout(() => (copied.value = false), 1800);
}
</script>

<template>
  <div class="report">
    <p :data-robotframework-id="`${ids}-page`">
      الصفحة: <strong>{{ page }}</strong>
    </p>
    <p
      class="muted"
      :data-robotframework-id="`${ids}-note`"
    >
      انسخ البلاغ وأرسله مع وصف ما رأيت. فيه هذه الصفحة، وآخر {{ ar(TRAIL_LEN) }} طلب للبيانات منذ بدأ البرنامج (ما فتحته
      من النصوص والرواة وغيرها، وما بحثت عنه)، ورقم الإصدار، وبصمة البيانات، فيُعاد بها ما رأيته كما رأيته. وليس فيه شيء من
      بياناتك الخاصة.
    </p>
    <p>
      العنوان الذي يُرسل إليه:
      <bdi
        class="address"
        dir="ltr"
        :data-robotframework-id="`${ids}-address`"
      >{{ ISSUES }}</bdi>
    </p>
    <div class="send">
      <button
        type="button"
        class="btn btn-small"
        title="نسخ البلاغ لإرساله مع وصف المشكلة"
        :data-robotframework-id="`${ids}-copy`"
        @click="copyTrail"
      >
        <i :class="['pi', copied ? 'pi-check' : 'pi-copy']" />
        {{ copied ? "نُسخ" : "نسخ البلاغ" }}
      </button>
      <a
        class="btn btn-small btn-outlined"
        :href="ISSUES"
        draggable="false"
        title="فتح الصفحة التي يُرسل إليها البلاغ، في متصفح الإنترنت"
        :data-robotframework-id="`${ids}-open`"
      >
        <i class="pi pi-external-link" />
        فتح صفحة البلاغات
      </a>
    </div>
    <DeveloperMail
      v-if="mail"
      class="developer"
      :data-robotframework-id="`${ids}-developer`"
    />
    <pre
      v-if="trail !== null"
      class="trail"
      dir="ltr"
      :data-robotframework-id="`${ids}-text`"
    >{{ trail }}</pre>
  </div>
</template>

<style scoped>
.report p {
  margin: 0 0 0.7rem;
}
.send {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
}
.send a:hover {
  text-decoration: none;
}
.report .developer {
  margin: 0.8rem 0 0;
}
.address {
  user-select: text;
  overflow-wrap: anywhere;
}
.trail {
  max-height: 16rem;
  overflow: auto;
  margin: 0.8rem 0 0;
  padding: 0.6rem 0.8rem;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface-2);
  font-family: ui-monospace, monospace;
  font-size: 0.8rem;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  text-align: left;
}
</style>
