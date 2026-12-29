<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ApiError, get, post, type Schemas } from "../api";
import { FONT_LABEL, FONTS, type TextFont } from "../fonts";
import { KEYS, named, RESULT_KEYS } from "../keys";
import { ANDROID } from "../phone";
import { ar, prefs, THEMES, UI_SCALE } from "../prefs";
import { app, clearError, guarded, UNVERIFIABLE } from "../store";
import ChoiceBar from "./ChoiceBar.vue";
import DeveloperMail from "./DeveloperMail.vue";
import ReportProblem from "./ReportProblem.vue";

const TEXT_FONTS = FONTS.map((f) => ({ value: f, label: FONT_LABEL[f], font: f }));
const UI_KEYS = `أكبر: ${KEYS["ui-bigger"]}، أصغر: ${KEYS["ui-smaller"]}، الحجم المعتاد: ${KEYS["ui-normal"]}`;

// the API on 127.0.0.1 for other programs (user.db's setting): off by default; a change takes effect at once
const loopback = ref<Schemas["LoopbackSetting"] | null>(null);
const port = ref("");
/** The port asked for is taken (409): nothing changed. */
const taken = ref<number | null>(null);

function shown(s: Schemas["Settings"] | undefined): void {
  if (s === undefined) return;
  loopback.value = s.loopback;
  port.value = String(s.loopback.port);
}

async function change(asked: Schemas["LoopbackChange"]): Promise<void> {
  clearError();
  taken.value = null;
  const done = await guarded(async () => {
    try {
      return await post("/v1/settings", { loopback: asked });
    } catch (e) {
      if (!(e instanceof ApiError && e.code === "conflict")) throw e;
      taken.value = asked.port ?? loopback.value?.port ?? null;
      return undefined;
    }
  });
  shown(done);
  // refused: the field shows the setting again
  if (done === undefined && loopback.value !== null) port.value = String(loopback.value.port);
}

/** The API's own page (Swagger), where it is read and tried: opened in the system's browser (the window never leaves its
 *  own page: app/src-tauri/src/lib.rs). */
const docs = computed(() => `http://localhost:${loopback.value?.port}/docs/`);
function setPort(): void {
  const p = Number(port.value);
  if (Number.isInteger(p) && p >= 1 && p <= 65535 && p !== loopback.value?.port) void change({ port: p });
}

// the setting is in user.db: with one of a newer version there is none to show (said at the start)
onMounted(async () => {
  // and on Android a program that is not seen is put to sleep: it serves no other
  if (!app.status.user_newer && !ANDROID) shown(await guarded(() => get("/v1/settings")));
});

// the built data against its pack's record (GET /v1/status, checked at every start in the background)
const integrity = computed(() => app.status.integrity);
const INTEGRITY: Record<Schemas["IntegrityState"], { text: string; icon: string }> = {
  checking: { text: "جارٍ التحقق من مطابقة البيانات للمصدر…", icon: "pi-spin pi-spinner" },
  ok: { text: "البيانات مطابقة للمصدر", icon: "pi-check-circle ok" },
  mismatch: { text: "البيانات تالفة، جارٍ إعادة تجهيزها", icon: "pi-exclamation-circle bad" },
  rebuilding: { text: "البيانات تالفة، جارٍ إعادة تجهيزها", icon: "pi-exclamation-circle bad" },
  unverifiable: { text: UNVERIFIABLE, icon: "pi-times-circle bad" },
};

/** The version, with the build it is when the build said it (`0.7.3.r351.gbacfeda`). A
 *  name to give in a report, kept in the Latin digits (as the source's sha256 is). */
const version = computed(() => [app.status.version, app.status.build].filter(Boolean).join("."));

/** The folded parts of «عن البرنامج»: one open at a time. */
const unfolded = ref<"keys" | "fonts" | null>(null);
function fold(part: "keys" | "fonts"): void {
  unfolded.value = unfolded.value === part ? null : part;
}
/** The shortcuts of someone who reads: BookViewer.vue's arrows, ResultBar.vue's, and the window's (keys.ts). */
const READER_KEYS = [
  { keys: ["←", "→"], does: "الحديث التالي، والسابق" },
  { keys: [RESULT_KEYS.next, RESULT_KEYS.previous], does: "النتيجة التالية، والسابقة، في حديث فتحته من قائمة" },
  { keys: [KEYS.back, KEYS.forward], does: "رجوع، وتقدّم" },
  { keys: ["/", named("Ctrl+K")], does: "البحث السريع" },
  { keys: [KEYS["next-tab"], KEYS["close-tab"]], does: "اللسان التالي، وإغلاق اللسان" },
  { keys: [KEYS["toggle-nav"]], does: "طيّ القائمة أو توسيعها" },
];
/** The fonts and their licences, as the files beside them say (src/fonts, @fontsource/amiri). */
const FONT_LICENCE: Record<TextFont, { name: string; licence: string; changed: boolean }> = {
  "Noto Naskh": { name: "Noto Naskh Arabic", licence: "OFL 1.1", changed: true },
  Amiri: { name: "Amiri", licence: "OFL 1.1", changed: false },
  Kitab: { name: "Kitab", licence: "OFL 1.1", changed: false },
  Nazli: { name: "Nazli", licence: "GPL", changed: true },
};

/** A UTC time of the API (`YYYY-MM-DDTHH:MM:SSZ`) as the local date and time, in the app's digits. */
function dateTime(iso: string): string {
  const t = new Date(iso);
  const two = (n: number): string => String(n).padStart(2, "0");
  return ar(`${t.getFullYear()}/${two(t.getMonth() + 1)}/${two(t.getDate())} ${two(t.getHours())}:${two(t.getMinutes())}`);
}
</script>

<template>
  <section
    class="page narrow"
    data-robotframework-id="settings-screen"
  >
    <div class="page-head">
      <h2>الإعدادات</h2>
    </div>

    <section class="card block">
      <h3>المظهر</h3>
      <div class="row">
        <span class="label">السمة</span>
        <ChoiceBar
          v-model="prefs.theme"
          :options="THEMES"
          ids="settings-theme"
          aria-label="السمة"
          data-robotframework-id="settings-theme"
        />
      </div>
      <div class="row">
        <span class="label">خط النص</span>
        <ChoiceBar
          v-model="prefs.textFont"
          :options="TEXT_FONTS"
          ids="settings-font"
          class="fonts"
          aria-label="خط النص"
          data-robotframework-id="settings-font"
        />
      </div>
      <div class="row">
        <span class="label">حجم نص الحديث</span>
        <input
          v-model.number="prefs.textSize"
          type="range"
          min="18"
          max="56"
          step="2"
          class="slider"
          aria-label="حجم نص الحديث"
          data-robotframework-id="settings-text-size"
        >
        <span class="muted num">{{ ar(prefs.textSize) }}</span>
      </div>
      <p
        class="sample"
        data-robotframework-id="settings-sample"
      >
        إِنَّمَا الْأَعْمَالُ بِالنِّيَّاتِ، وَإِنَّمَا لِكُلِّ امْرِئٍ مَا نَوَى
      </p>
      <div class="row">
        <span
          class="label"
          :title="UI_KEYS"
        >حجم الواجهة</span>
        <input
          v-model.number="prefs.uiScale"
          type="range"
          :min="UI_SCALE.min"
          :max="UI_SCALE.max"
          :step="UI_SCALE.step"
          class="slider"
          aria-label="حجم الواجهة"
          :title="UI_KEYS"
          data-robotframework-id="settings-ui-size"
        >
        <span
          class="muted num"
          data-robotframework-id="settings-ui-size-value"
        >{{ ar(prefs.uiScale) }}٪</span>
        <button
          type="button"
          class="btn btn-text btn-secondary btn-small"
          :disabled="prefs.uiScale === UI_SCALE.normal"
          :title="`الحجم المعتاد (${KEYS['ui-normal']})`"
          data-robotframework-id="settings-ui-size-normal"
          @click="prefs.uiScale = UI_SCALE.normal"
        >
          المعتاد
        </button>
      </div>
      <p
        class="muted small"
        data-robotframework-id="settings-ui-size-note"
      >
        القوائم والألسنة والأزرار والبطاقات والنوافذ وشجرة الأسانيد: كل شيء إلا نص الحديث، فله حجمه أعلاه.
        <kbd>{{ KEYS["ui-bigger"] }}</kbd> أو <kbd>{{ named("Ctrl++") }}</kbd> للتكبير، و<kbd>{{ KEYS["ui-smaller"] }}</kbd> للتصغير، و<kbd>{{ KEYS["ui-normal"] }}</kbd> للحجم المعتاد.
      </p>
    </section>

    <section class="card block">
      <h3>البيانات</h3>
      <p data-robotframework-id="settings-status">
        <i :class="['pi', app.status.content ? 'pi-check-circle ok' : 'pi-exclamation-circle bad']" />
        {{ app.status.content ? "مفتوحة" : "غير مفتوحة" }}{{ app.status.search ? " مع الفهرس" : "" }}
      </p>
      <template v-if="integrity">
        <p
          data-robotframework-id="settings-integrity"
          :data-state="integrity.state"
        >
          <i :class="['pi', INTEGRITY[integrity.state].icon]" />
          {{ INTEGRITY[integrity.state].text }}
        </p>
        <p
          class="muted small"
          data-robotframework-id="settings-integrity-source"
        >
          بصمة المصدر (<bdi dir="ltr">SHA-256</bdi>):
          <bdi
            dir="ltr"
            class="hash"
            data-robotframework-id="settings-integrity-sha256"
          >{{ integrity.source_sha256 }}</bdi>
        </p>
        <p
          v-if="integrity.checked_at"
          class="muted small"
          data-robotframework-id="settings-integrity-checked"
        >
          آخر تحقق: <bdi>{{ dateTime(integrity.checked_at) }}</bdi>
        </p>
      </template>
    </section>

    <section
      v-if="loopback !== null"
      class="card block"
    >
      <h3>الوصول من البرامج الأخرى</h3>
      <p class="muted">
        يتيح لبرامج هذا الحاسوب قراءة الموسوعة، ولا يصل إليها غيره.
      </p>
      <div class="row">
        <span class="label">الحالة</span>
        <span
          data-robotframework-id="settings-loopback-state"
          :data-state="loopback.running ? 'on' : 'off'"
        >
          <i :class="['pi', loopback.running ? 'pi-check-circle ok' : 'pi-minus-circle off']" />
          {{ loopback.running ? "يعمل" : "متوقف" }}
        </span>
        <button
          type="button"
          class="btn btn-small"
          :class="{ 'btn-secondary': loopback.enabled }"
          :title="loopback.enabled ? 'إيقاف الوصول من البرامج الأخرى' : 'تشغيل الوصول من البرامج الأخرى'"
          data-robotframework-id="settings-loopback-turn"
          @click="change({ enabled: !loopback.enabled })"
        >
          <i class="pi pi-power-off" />
          {{ loopback.enabled ? "إيقاف" : "تشغيل" }}
        </button>
      </div>
      <div class="row">
        <span class="label">العنوان</span>
        <a
          v-if="loopback.running"
          :href="docs"
          dir="ltr"
          title="صفحة الواجهة البرمجية، تُفتح في متصفح الإنترنت"
          data-robotframework-id="settings-loopback-docs"
        >{{ docs }}</a>
        <span
          v-else
          class="muted"
          data-robotframework-id="settings-loopback-docs-off"
        ><bdi dir="ltr">{{ docs }}</bdi> (بعد التشغيل)</span>
      </div>
      <form
        class="row"
        @submit.prevent="setPort"
      >
        <label
          class="label"
          for="settings-loopback-port"
        >المنفذ</label>
        <input
          id="settings-loopback-port"
          v-model="port"
          class="field port"
          dir="ltr"
          inputmode="numeric"
          data-robotframework-id="settings-loopback-port"
          @change="setPort"
        >
      </form>
      <p
        v-if="loopback.enabled && !loopback.running && taken === null"
        class="bad"
        data-robotframework-id="settings-loopback-down"
      >
        الخادم المحلي لا يعمل: كان المنفذ <bdi dir="ltr">{{ loopback.port }}</bdi> مشغولًا ببرنامج آخر حين بدأ البرنامج.
        اختر منفذًا آخر، أو أوقفه ثم شغّله حين يفرغ المنفذ.
      </p>
      <p
        v-if="taken !== null"
        class="bad"
        data-robotframework-id="settings-loopback-taken"
      >
        المنفذ <bdi dir="ltr">{{ taken }}</bdi> مشغول ببرنامج آخر، فلم يتغيّر شيء.
      </p>
    </section>

    <section class="card block">
      <h3>بلّغ عن مشكلة</h3>
      <p class="muted">
        من أي صفحة: زر «بلّغ عن مشكلة» في أعلى النافذة، فيُذكر في البلاغ ما كنت تراه.
      </p>
      <ReportProblem ids="settings-report" />
    </section>

    <section
      class="card block about"
      data-robotframework-id="settings-about"
    >
      <h3>عن البرنامج</h3>
      <p>
        موسوعة طالب الحديث برنامج لدراسة الحديث وعلومه.
      </p>
      <p>
        في البيانات أخطاء معروفة: بعض الرواة مكرر، وبعض النصوص مربوط خطأً براوٍ أو بموضوع، وهي قيد المراجعة. إن رأيت خطأ
        فاضغط «بلّغ عن مشكلة» في أعلى النافذة، وانسخ البلاغ لترسله مع وصف ما رأيت.
      </p>
      <p>
        برنامج حر برخصة <bdi dir="ltr">GPL-3.0</bdi>
      </p>
      <p
        v-if="version"
        data-robotframework-id="settings-version"
      >
        الإصدار <bdi
          dir="ltr"
          class="version"
          data-robotframework-id="settings-version-number"
        >{{ version }}</bdi>
      </p>
      <DeveloperMail data-robotframework-id="settings-developer" />
      <button
        type="button"
        class="fold"
        :aria-expanded="unfolded === 'keys'"
        data-robotframework-id="settings-about-keys"
        @click="fold('keys')"
      >
        <i :class="['pi', unfolded === 'keys' ? 'pi-chevron-down' : 'pi-chevron-left']" />
        اختصارات القارئ
      </button>
      <ul
        v-if="unfolded === 'keys'"
        class="facts"
        data-robotframework-id="settings-about-keys-list"
      >
        <li
          v-for="k in READER_KEYS"
          :key="k.does"
        >
          <span class="fact"><template
            v-for="(key, i) in k.keys"
            :key="key"
          >{{ i > 0 ? " " : "" }}<kbd>{{ key }}</kbd></template></span>
          <span>{{ k.does }}</span>
        </li>
      </ul>
      <button
        type="button"
        class="fold"
        :aria-expanded="unfolded === 'fonts'"
        data-robotframework-id="settings-about-fonts"
        @click="fold('fonts')"
      >
        <i :class="['pi', unfolded === 'fonts' ? 'pi-chevron-down' : 'pi-chevron-left']" />
        الخطوط والأيقونات ورخصها
      </button>
      <ul
        v-if="unfolded === 'fonts'"
        class="facts"
        data-robotframework-id="settings-about-fonts-list"
      >
        <li
          v-for="f in FONTS"
          :key="f"
        >
          <span class="fact">{{ FONT_LABEL[f] }}</span>
          <span>
            <bdi dir="ltr">{{ FONT_LICENCE[f].name }}</bdi>، برخصة <bdi dir="ltr">{{ FONT_LICENCE[f].licence }}</bdi>{{ FONT_LICENCE[f].changed ? "، وقد عُدّل لهذا البرنامج" : "" }}
          </span>
        </li>
        <li data-robotframework-id="settings-about-icons">
          <span class="fact">الأيقونات</span>
          <span>
            <bdi dir="ltr">PrimeIcons 7</bdi>، <bdi dir="ltr">© 2018-2021 PrimeTek</bdi>، برخصة <bdi dir="ltr">MIT</bdi>
          </span>
        </li>
      </ul>
    </section>
  </section>
</template>

<style scoped>
.narrow {
  max-width: 48rem;
}
.block {
  padding: 1rem 1.4rem 1.2rem;
  margin-bottom: 1rem;
}
.block h3 {
  font-size: 1.1rem;
  margin-bottom: 0.8rem;
}
.row {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.5rem 0;
}
.label {
  width: 8rem;
  color: var(--muted);
}
.fonts {
  flex-wrap: wrap;
}
.fonts :deep(button) {
  font-size: 1.15rem;
  line-height: 1.3;
}
.slider {
  width: 14rem;
  accent-color: var(--accent);
}
.sample {
  font-family: var(--text-font);
  font-size: var(--reader-size);
  line-height: 2;
  background: var(--reader-bg);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 0.5rem 1.2rem;
  margin: 0.6rem 0 0;
}
.port {
  width: 7rem;
}
.ok {
  color: var(--good);
}
.bad {
  color: var(--bad);
}
.off {
  color: var(--muted);
}
.small {
  font-size: 0.85rem;
  margin-top: 0.3rem;
}
/* a key, left to right whole beside the Arabic (a bdi's «Ctrl+=» was drawn «=+Ctrl» in WebKitGTK) */
kbd {
  display: inline-block;
  direction: ltr;
  padding: 0 0.3rem;
  border: 1px solid var(--border);
  border-radius: 4px;
  font: inherit;
  line-height: 1.4;
}
.about p {
  margin: 0 0 0.6rem;
}
/* a part folded, as a narrator's books are (NarratorsScreen.vue) */
.fold {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.25rem 0.3rem;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.fold:hover {
  background: var(--surface-2);
}
.fold[aria-expanded="true"] {
  color: var(--accent);
  font-weight: 600;
}
.fold .pi {
  font-size: 0.8rem;
  color: var(--muted);
}
.facts {
  list-style: none;
  margin: 0.2rem 0 0.6rem;
  padding-inline-start: 1.6rem;
}
.facts li {
  display: flex;
  gap: 1rem;
  padding: 0.2rem 0;
}
.fact {
  flex: none;
  width: 11rem;
  color: var(--muted);
}
.version {
  font-family: ui-monospace, monospace;
  user-select: all;
}
/* the sha256 is 64 hex digits: it may break anywhere on a narrow window */
.hash {
  font-family: ui-monospace, monospace;
  word-break: break-all;
}
/* a phone */
@media (max-width: 36rem) {
  .row {
    flex-wrap: wrap;
    gap: 0.4rem 1rem;
  }
  .label {
    width: 100%;
  }
}
</style>
