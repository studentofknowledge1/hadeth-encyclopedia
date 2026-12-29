<script lang="ts">
// A scholar's words with the terms of the science in them (../terms.ts) as links to their entries in «المصطلحات», in a
// tab of their own: «ثقة يدلس»; resting on one shows its definition (../termCard.ts). The words are his, drawn as
// they are, to the space; a term is underlined as a word that has an explanation is in a text.
import { defineComponent, h } from "vue";
import { closeCard } from "../narratorCard";
import { closeRefCard } from "../refCard";
import { open } from "../router";
import { closeTermCard, enterTerm, leaveTerm } from "../termCard";
import { termPath, termRuns } from "../terms";

export default defineComponent({
  name: "TermText",
  props: { text: { type: String, required: true } },
  setup(props) {
    const go = (e: Event, node: number): void => {
      e.preventDefault();
      closeCard();
      closeRefCard();
      closeTermCard();
      open(termPath(node));
    };
    return () =>
      termRuns(props.text).map(({ text, term }) =>
        term === undefined ? text : (
          h("a", {
            class: "term-link",
            href: `#${termPath(term)}`,
            "data-robotframework-id": `term-${term}`,
            onClick: (e: Event) => go(e, term),
            onMouseenter: (e: Event) => enterTerm(term, e.currentTarget as Element),
            onMouseleave: leaveTerm,
            onFocus: (e: Event) => enterTerm(term, e.currentTarget as Element, true),
            onBlur: leaveTerm,
          }, text)
        ),
      );
  },
});
</script>

<style>
.term-link {
  color: inherit;
  text-decoration: none;
  border-bottom: 1px dotted var(--muted);
}
.term-link:hover {
  background: var(--accent-soft);
  text-decoration: none;
}
</style>
