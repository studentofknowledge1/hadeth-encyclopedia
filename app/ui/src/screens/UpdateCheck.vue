<script setup lang="ts">
// «التحقق من التحديثات» (update.ts): what the check found, in the dialog of App.vue. What came from the network is shown as
// text alone, and the download opens our own page of the releases, never an address of the answer.
import { computed } from "vue";
import { dayOf } from "../backup";
import { RELEASE } from "../outside";
import { ANDROID } from "../phone";
import { ar } from "../prefs";
import { app } from "../store";
import { checkForUpdates, update } from "../update";

const newest = computed(() => update.newer[0]);
const told = computed(() => update.newer.filter((r) => r.changes.length > 0));
/** Where the program may have come from the AUR. */
const LINUX = !ANDROID && /Linux/.test(navigator.userAgent);
</script>

<template>
  <div
    class="update"
    data-robotframework-id="update"
  >
    <p
      role="status"
      :data-robotframework-id="`update-${update.state}`"
    >
      <template v-if="update.state === 'checking'">
        <i class="pi pi-spin pi-spinner" />
        جارٍ التحقق…
      </template>
      <template v-else-if="update.state === 'latest'">
        <i class="pi pi-check-circle" />
        لديك أحدث إصدار: <bdi dir="ltr">{{ app.status.version }}</bdi>
      </template>
      <template v-else-if="update.state === 'newer' && newest">
        صدر الإصدار <strong><bdi dir="ltr">{{ newest.version }}</bdi></strong>{{ newest.day ? ` يوم ${ar(dayOf(newest.day))}` : "" }}، وإصدارك <bdi dir="ltr">{{ app.status.version }}</bdi>.
      </template>
      <template v-else>
        تعذّر التحقق من التحديثات. أعد المحاولة، أو انظر آخر إصدار في صفحة التنزيل.
      </template>
    </p>
    <div
      v-if="update.state === 'newer' && told.length > 0"
      class="changes"
      tabindex="0"
      role="region"
      aria-label="ما الجديد"
      data-robotframework-id="update-changes"
    >
      <section
        v-for="r in told"
        :key="r.version"
      >
        <h4>الجديد في الإصدار <bdi dir="ltr">{{ r.version }}</bdi></h4>
        <template
          v-for="(piece, i) in r.changes"
          :key="i"
        >
          <ul v-if="piece.kind === 'list'">
            <li
              v-for="(item, j) in piece.items"
              :key="j"
            >
              {{ item }}
            </li>
          </ul>
          <component
            :is="piece.kind === 'heading' ? 'h5' : 'p'"
            v-else
          >
            {{ piece.text }}
          </component>
        </template>
      </section>
    </div>
    <div
      v-if="update.state === 'newer' || update.state === 'failed'"
      class="do"
    >
      <button
        v-if="update.state === 'failed'"
        type="button"
        class="btn btn-small"
        data-robotframework-id="update-again"
        @click="checkForUpdates"
      >
        <i class="pi pi-refresh" />
        أعد المحاولة
      </button>
      <a
        :class="['btn', 'btn-small', { 'btn-outlined': update.state === 'failed' }]"
        :href="RELEASE"
        draggable="false"
        title="فتح صفحة التنزيل في متصفح الإنترنت"
        data-robotframework-id="update-download"
      >
        <i :class="['pi', update.state === 'newer' ? 'pi-download' : 'pi-external-link']" />
        {{ update.state === "newer" ? "تنزيل الإصدار الجديد" : "فتح صفحة التنزيل" }}
      </a>
    </div>
    <p
      v-if="LINUX && update.state === 'newer'"
      class="muted arch"
      data-robotframework-id="update-arch"
    >
      إن ثبّتَّ البرنامج من <bdi dir="ltr">AUR</bdi> في <bdi dir="ltr">Arch</bdi> فحدّثه بالأمر <bdi dir="ltr"><code>yay -Syu</code></bdi>
    </p>
  </div>
</template>

<style scoped>
.update p {
  margin: 0 0 0.7rem;
}
.changes {
  max-height: min(18rem, 40vh);
  overflow: auto;
  margin-bottom: 0.9rem;
  padding: 0.6rem 0.9rem;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface-2);
  overflow-wrap: anywhere;
}
.changes section + section {
  margin-top: 0.9rem;
}
.changes h4,
.changes h5 {
  margin: 0 0 0.35rem;
  font-size: 1rem;
}
.changes ul {
  margin: 0 0 0.35rem;
  padding-inline-start: 1.3rem;
}
.do {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
}
.do a:hover {
  text-decoration: none;
}
.update .arch {
  margin: 0.8rem 0 0;
}
.arch code {
  user-select: text;
}
</style>
