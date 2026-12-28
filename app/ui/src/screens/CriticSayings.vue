<script setup lang="ts">
// Sayings on a narrator under their critics («أقوال العلماء», and the sayings of each type of «تصنيفات خاصة»): a
// critic's heading (with a mark when the program found the name), each text with where it is quoted under it, a
// reference (ReferenceLink.vue) showing the saying's passage in its card on hover and opening the book there in a new
// tab on a click. The slot `saying` adds a line under a saying. The services panel shows the judgments on a hadith
// («الحكم على الحديث») with it, by scholar, the terms of the science in them linked to their entries (TermText.vue); not
// in the sayings on a narrator, where the same words are said of a man.
import { type CriticRun, type ShownSaying, INFERRED_TITLE, criticName, sayingKey } from "../sayings";
import NarratorName from "./NarratorName.vue";
import ReferenceLink from "./ReferenceLink.vue";
import TermText from "./TermText.vue";

withDefaults(defineProps<{
  runs: readonly CriticRun[];
  /** The critics' heading level: 4 under the tabs, 5 under a type's heading. */
  level?: 4 | 5;
  /** The first word of the elements' test ids: «narrator» in the narrator screen, «judgment» in the services panel. */
  rf?: "narrator" | "judgment";
}>(), { level: 4, rf: "narrator" });
defineSlots<{ saying?: (props: { saying: ShownSaying }) => unknown }>();
</script>

<template>
  <section
    v-for="run in runs"
    :key="run.key"
    class="critic"
    :data-robotframework-id="`${rf}-critic`"
  >
    <component
      :is="`h${level}`"
      class="critic-name"
    >
      <span :data-robotframework-id="`${rf}-critic-name`"><template v-if="run.group.names.length === 0">{{ criticName(run.group) }}</template><template
        v-for="(name, i) in run.group.names"
        :key="i"
      >{{ i > 0 ? "، " : "" }}<NarratorName
        :id="run.group.narrator_ids[i]"
        :name="name"
        speaker
        :data-robotframework-id="`${rf}-critic-link`"
      /></template></span>
      <i
        v-if="run.group.inferred"
        class="pi pi-info-circle inferred"
        role="img"
        :title="INFERRED_TITLE[run.group.inferred]"
        :aria-label="INFERRED_TITLE[run.group.inferred]"
        :data-robotframework-id="`${rf}-critic-inferred`"
      />
      <i
        v-else-if="run.group.names.length === 0"
        class="pi pi-info-circle inferred"
        role="img"
        title="لا تسمّي البيانات قائل هذا القول، ولا يسمّيه النص."
        aria-label="لا تسمّي البيانات قائل هذا القول، ولا يسمّيه النص."
      />
    </component>
    <article
      v-for="s in run.sayings"
      :key="sayingKey(s)"
      class="say"
      :data-robotframework-id="`${rf}-saying`"
    >
      <p v-if="s.text">
        <TermText
          v-if="rf === 'judgment'"
          :text="s.text"
        />
        <template v-else>
          {{ s.text }}
        </template>
      </p>
      <p
        v-else
        class="muted no-text"
      >
        لم يُنقل نص القول، وهو في مصدره.
      </p>
      <ul
        v-if="s.refs.length > 0"
        class="refs"
      >
        <li
          v-for="r in s.refs"
          :key="r.node_id"
        >
          <ReferenceLink
            :node="r.node_id"
            :links="r.link_ids"
            :book="r.book_title"
            :part="r.part"
            :page="r.page"
            :number="r.hadith_number"
            :data-robotframework-id="`${rf}-saying-ref`"
          />
        </li>
      </ul>
      <slot
        name="saying"
        :saying="s"
      />
    </article>
  </section>
</template>

<style scoped>
.say {
  padding: 0.7rem 0;
  border-bottom: 1px solid var(--border);
}
.say p {
  margin: 0.2rem 0 0;
  font-family: var(--text-font);
  font-size: 1.15rem;
  line-height: 2;
}
.critic + .critic {
  margin-top: 0.9rem;
}
.critic-name {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  margin: 0;
  padding: 0.35rem 0 0.15rem;
  border-bottom: 2px solid var(--accent-soft);
  color: var(--accent);
  font-size: 1.05rem;
}
h5.critic-name {
  border-bottom-width: 1px;
  font-size: 0.98rem;
}
.critic-name .inferred {
  font-size: 0.8rem;
  color: var(--muted);
  cursor: help;
}
.critic .say:last-child {
  border-bottom: none;
}
.say .no-text {
  font-family: var(--ui-font);
  font-size: 0.9rem;
}
.refs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.2rem 1.1rem;
  list-style: none;
  margin: 0.15rem 0 0;
  padding: 0;
  font-size: 0.88rem;
}
</style>
