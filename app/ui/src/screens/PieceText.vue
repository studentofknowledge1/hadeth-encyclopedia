<script lang="ts">
// A text of the books with its markup shown the way a student reads it: the chain of narrators apart from the text of the
// hadith (matn), narrators as links, the words of transmission (حدثنا, أخبرنا, عن) in their own colour, page marks small,
// and a click on a rare word (غريب), a proper name, a place or a verse opens what the lexicons say about it. Its paragraphs,
// its lines of poetry and its notes are shown as the source has them, a long hadith in paragraphs (prose.ts).
import { defineComponent, h, nextTick, onBeforeUnmount, type PropType, ref, type VNode } from "vue";
import { get, type Schemas } from "../api";
import { latest } from "../latest";
import { isHidden, linksOf, plainLines } from "../markup";
import { ar, num } from "../prefs";
import { guarded } from "../store";
import { open } from "../router";
import { closeOnScroll, place, showBeside, type Target } from "../popover";
import { gradeOfNarrator } from "../grade";
import GradeDot from "./GradeDot.vue";
import ReferenceLink from "./ReferenceLink.vue";
import { type Mark, putMarks, splitMarks, withoutMarks } from "../marks";
import { BREAK, hasWords, isTail, lastWords, lemmas, paragraphs, SKIPPED, unindented } from "../prose";
import { explanation, indexKinds, indexOfTag, PASSAGE_ROLES, type Read } from "../vocabulary";
import type { AskedWord } from "../wordAt";

type TextNode = Schemas["ServiceText"];

/** The tags of a scholar's saying in a book's text (a critic's saying, the author's words, a grade, a judgment
 *  after a hadith in its book: «نقد_الراوي», the only tag of 10,345 judgments' passages; a scholar's saying on a topic
 *  of the hadith sciences: «قول_عالم», the only tag of all 269 such passages): a reference opens the text with
 *  the saying's element marked by its link (`passages`). A matn of the same text can carry the same number, so a matn
 *  is marked only for a link no saying of the text carries: the passage a service text gives on a hadith
 *  (`hadith_service.reserve`) is a matn, the only element with its link (all 355,424 found). The
 *  definition of a term («شرح_مصطلح», by the term's number, alone or in a list) is one, opened from the term's card.
 *  Other tags are never marked. */
const PASSAGE_TAGS = new Set(["نقد", "قول", "رتبة", "نقد_الراوي", "قول_عالم", "شرح_مصطلح"]);
const MATN = "متن";

function link(el: Element): number | undefined {
  const raw = el.getAttribute("ربط");
  return raw !== null && /^\s*\d+\s*$/.test(raw) ? Number(raw) : undefined;
}

function holdsMatn(n: Node): boolean {
  if (n.nodeType !== 1) return false;
  const el = n as Element;
  return el.tagName === "متن" || el.getElementsByTagName("متن").length > 0;
}

export default defineComponent({
  name: "PieceText",
  props: {
    content: { type: String as PropType<string | null>, default: null },
    reader: Boolean,
    /** The words to mark, by their places in `content` (marks.ts). */
    marks: { type: Array as PropType<readonly Mark[]>, default: () => [] },
    /** The links of the passages to mark (a saying's place in its source: the narrator's «أقوال العلماء»). */
    passages: { type: Array as PropType<readonly number[]>, default: () => [] },
  },
  emits: ["link"],
  setup(props, { emit }) {
    const pop = ref<HTMLElement | null>(null);
    /** The popover is mounted at the first word opened: a list of texts carries none until then. */
    const popped = ref(false);
    /** The word it is open on, to place it again when its content has come; and its scroll watch while open. */
    let opener: Target | null = null;
    let stopScroll: (() => void) | null = null;
    function toggled(e: Event): void {
      stopScroll?.();
      stopScroll = (e as ToggleEvent).newState === "open" && pop.value ? closeOnScroll(pop.value) : null;
      if (stopScroll === null) opener = null;
    }
    onBeforeUnmount(() => stopScroll?.());
    /** Places the open popover again on its word, as its content changed size. */
    async function replace(): Promise<void> {
      await nextTick();
      if (pop.value && opener && stopScroll) place(pop.value, opener);
    }
    const entry = ref<{ title: string; texts: TextNode[]; busy: boolean; failed?: boolean; places?: number; link?: string }>({
      title: "",
      texts: [],
      busy: false,
    });
    // which tags are index entries is data (index_kind.tag), read once for every text
    if (indexOfTag.value.size === 0) void indexKinds().catch(() => undefined);
    const terms = latest();

    async function openTerm(e: Event, tag: string, id: number, word: string): Promise<void> {
      const kind = indexOfTag.value.get(tag);
      const read = explanation(tag, id);
      if (read === undefined && kind === undefined) return;
      const target = e.currentTarget as HTMLElement | null;
      const title = withoutMarks(word).trim();
      if (read !== undefined) return explain(target, title, read);
      const ticket = terms();
      await say(target, title);
      const at = await guarded(() => get("/v1/attribute-nodes", { source: "hadith", tag, value: String(id) }));
      if (!ticket()) return;
      entry.value = { title, texts: [], busy: false, failed: at === undefined, places: at?.length ?? 0, link: `/reference/indexes/${kind?.id}/${id}` };
      await replace();
    }

    /** The popover opened beside a word, its content to come. */
    async function say(target: Target | null, title: string): Promise<void> {
      entry.value = { title, texts: [], busy: true };
      if (!popped.value) {
        popped.value = true;
        await nextTick();
      }
      if (pop.value && target) {
        opener = target;
        showBeside(pop.value, target);
      }
    }

    /** What a lexicon says of a word, beside it. */
    async function explain(target: Target | null, title: string, read: Read): Promise<void> {
      const ticket = terms();
      await say(target, title);
      const texts = await guarded(read);
      if (!ticket()) return;
      entry.value = { title, texts: texts ?? [], busy: false, failed: texts === undefined };
      await replace();
    }
    /** A word the text does not mark, whose meaning was asked for in the menu of the right click. */
    const asked = (e: CustomEvent<AskedWord>): void => void explain(e.detail.at, e.detail.word, e.detail.read);

    /** Brackets get their own right-to-left run: the web view of some systems leaves them unmirrored between Arabic words. */
    function bracketed(t: string): (VNode | string)[] {
      if (!/[()[\]]/.test(t)) return [t];
      return t.split(/([()[\]])/).filter((x) => x !== "").map((x) => (/^[()[\]]$/.test(x) ? h("span", { class: "br" }, x) : x));
    }

    /** A run of text, the words to mark marked. */
    const written = (t: string): (VNode | string)[] =>
      splitMarks(t).flatMap((p) => (p.word === undefined ? bracketed(p.text) : [h("mark", bracketed(p.text))]));

    /** Where the drawing is in the text: words drawn before, a break of the source met since, a paragraph just begun,
     *  inside a commentary («شرح») or a line of poetry, and the last words of the text. */
    let flow = { begun: false, broken: false, opens: true, sharh: false, line: false, last: null as Node | null };

    /** The space between two paragraphs, put before what has words, once for a run of breaks: none again until words
     *  are drawn. */
    function paragraph(): VNode[] {
      const gap = flow.broken && flow.begun && !flow.line;
      if (gap) Object.assign(flow, { opens: true, begun: false });
      flow.broken = false;
      // the line ended first: WebKit spreads the words of a line that only a block ends (inside a matn) over its width
      return gap ? [h("br"), h("span", { class: "par" })] : [];
    }

    function text(node: Node): (VNode | string)[] {
      const t = unindented(node.textContent ?? "");
      if (isTail(t)) return written(t);
      const out: (VNode | string)[] = paragraph();
      const parts = flow.sharh && !flow.line ? lemmas(t, flow.opens) : [{ text: t, said: false }];
      Object.assign(flow, { opens: false, begun: true });
      for (const p of parts) out.push(...(p.said ? [h("b", { class: "said" }, written(p.text))] : written(p.text)));
      return out;
    }

    /** The lines of a poem, the two halves of each side by side (`<شطر_بيت>`), as printed; an uneven number of halves
     *  one under the other, none paired by guess. */
    function poem(el: Element): VNode {
      const kids = Array.from(el.childNodes);
      const half = (n: Node): boolean => (n as Element).tagName === "شطر_بيت";
      const pair = kids.filter(half).length % 2 === 0 ? 2 : 1;
      const out: (VNode | string)[] = [];
      let line: (VNode | string)[] = [];
      let halves = 0;
      const end = (): void => {
        if (line.length > 0) out.push(h("span", { class: "bayt" }, line));
        [line, halves] = [[], 0];
      };
      Object.assign(flow, { begun: true, broken: false, opens: false, line: true });
      for (const c of kids) {
        if (half(c)) {
          line.push(h("span", { class: ["shatr", { alone: pair === 1 }] }, walk(c)), " ");
          if (++halves === pair) end();
        } else line.push(...walk({ childNodes: [c] } as unknown as Node));
      }
      end();
      Object.assign(flow, { broken: false, line: false });
      return h("span", { class: "poem" }, out);
    }

    /** The edition's notes, after the text, each with the number its place has in it. */
    function notes(el: Element): VNode {
      flow = { ...flow, begun: false, broken: false, sharh: false };
      return h("span", { class: "notes" }, Array.from(el.getElementsByTagName("FootNote"), (n) =>
        h("span", { class: "note-line", "data-robotframework-id": "text-note" }, [noteNumber(n), " ", ...walk(n)])));
    }
    const noteNumber = (el: Element): VNode => h("span", { class: "note-no", "data-digits": "app" }, ar(el.getAttribute("ID")));

    function walk(node: Node): (VNode | string)[] {
      const out: (VNode | string)[] = [];
      const kids = Array.from(node.childNodes);
      for (let i = 0; i < kids.length; i++) {
        const c = kids[i];
        if (c.nodeType === 3) {
          out.push(...text(c));
        } else if (c.nodeType === 1 && (c as Element).tagName === BREAK) {
          flow.broken = true;
        } else if (c.nodeType === 1 && (c as Element).tagName === "الصفحات") {
          // consecutive page marks (a text that spans pages ends with all of them) are one mark with a range
          const run: Element[] = [c as Element];
          let j = i + 1;
          while (j < kids.length) {
            const k = kids[j];
            if (k.nodeType === 1 && (k as Element).tagName === "الصفحات") run.push(k as Element);
            else if (!(k.nodeType === 3 && (k.textContent ?? "").trim() === "")) break;
            j++;
          }
          i = j - 1;
          // the page a paragraph begins on is said at its start; the pages after the last words stay on their line
          if (flow.broken && flow.last && c.compareDocumentPosition(flow.last) & Node.DOCUMENT_POSITION_FOLLOWING) out.push(...paragraph());
          out.push(pageMark(run));
        } else if (c.nodeType === 1) {
          // the space before a link, a mark or a matn, not inside it
          if (flow.broken && (c as Element).tagName !== "شعر" && hasWords(c)) out.push(...paragraph());
          out.push(...element(c as Element));
        }
      }
      return out;
    }

    function pageMark(run: Element[]): VNode {
      const at = (e: Element): [string | null, string | null] => [e.getAttribute("جزء"), e.getAttribute("صفحة")];
      const [p1, g1] = at(run[0]);
      const [p2, g2] = at(run[run.length - 1]);
      const from = `جزء ${ar(p1)} صفحة ${ar(g1)}`;
      const label =
        run.length === 1 ? `ص ${ar(g1)}` : p1 === p2 ? `ص ${ar(g1)}–${ar(g2)}` : `ج${ar(p1)} ص${ar(g1)} – ج${ar(p2)} ص${ar(g2)}`;
      return h("span", { class: "pg", "data-digits": "app", title: run.length === 1 ? from : `${from} إلى جزء ${ar(p2)} صفحة ${ar(g2)}` }, label);
    }

    /** The links asked for that a saying of the text carries (set as the text is drawn): a matn with one is not
     *  marked. */
    let sayings = new Set<number>();

    /** An element, inside a mark when it is a passage asked for. */
    function element(el: Element): (VNode | string)[] {
      const shown = drawn(el, link(el));
      const id = props.passages.length === 0 ? undefined : linksOf(el).find((l) => props.passages.includes(l));
      if (id === undefined) return shown;
      if (!PASSAGE_TAGS.has(el.tagName) && !(el.tagName === MATN && !sayings.has(id))) return shown;
      return [h("span", { class: "passage", "data-robotframework-id": "viewer-passage", "data-link": id }, shown)];
    }

    function drawn(el: Element, id: number | undefined): (VNode | string)[] {
      const tag = el.tagName;
      if (tag === "هامش") {
        const note = el.ownerDocument.querySelector(`FootNote[ID="${el.getAttribute("ID") ?? ""}"]`);
        return note ? [h("sup", { class: "note-at", title: withoutMarks(note.textContent ?? "").trim() }, noteNumber(el))] : [];
      }
      if (tag === "Margin") return el.getElementsByTagName("FootNote").length > 0 ? [notes(el)] : [];
      if (tag === "شعر") return [poem(el)];
      if (SKIPPED.has(tag) || isHidden(tag)) return [];
      // a narrator inside a narrator (the data marks مسروق, the chain's last, and the athar's owner, the same man, as
      // two nested tags): one link and one dot, the outer's
      if (tag === "راوي" && el.parentElement?.closest("راوي")) return walk(el);
      if (tag === "راوي" && id !== undefined) {
        const kind = el.getAttribute("نوع") === "راوي_الحديث" ? "who companion" : "who";
        return [
          h(
            "a",
            {
              class: kind,
              href: `#/narrator/${id}`,
              "data-robotframework-id": `text-narrator-${id}`,
              onClick: (e: Event) => {
                e.preventDefault();
                emit("link", tag, id);
              },
            },
            // the dot once the grade has come (a «?» shown meanwhile would say "no grade" wrongly)
            [gradeOfNarrator(id) ? h(GradeDot, { verdict: gradeOfNarrator(id), class: "who-dot" }) : null, ...walk(el)],
          ),
        ];
      }
      if (id !== undefined && (explanation(tag, id) !== undefined || indexOfTag.value.has(tag))) {
        return [
          h(
            "span",
            {
              class: "term",
              "data-tag": tag,
              role: "button",
              tabindex: 0,
              onClick: (e: Event) => void openTerm(e, tag, id, el.textContent ?? ""),
              onKeydown: (e: KeyboardEvent) => {
                if (e.key !== "Enter" && e.key !== " ") return;
                // Space opens the word, as Enter does, instead of scrolling the page
                e.preventDefault();
                void openTerm(e, tag, id, el.textContent ?? "");
              },
            },
            walk(el),
          ),
        ];
      }
      // a quoted hadith's role in the discussion («الربط بالمخالف»: الأصل، المخالف، الناسخ، المنسوخ), named before it
      const role = PASSAGE_ROLES[tag];
      if (role !== undefined && holdsMatn(el)) {
        return [
          h("span", { class: "role-of" }, [
            h("span", { class: ["role-tag", role.main ? "main" : "other"], "data-robotframework-id": "text-role" }, role.label),
            ...walk(el),
          ]),
        ];
      }
      if (tag === "صيغة_تحديث") return [h("span", { class: "sigha" }, walk(el))];
      if (tag === "متن") return [h("span", { class: "matn" }, walk(el))];
      if (tag === "قرآن" && flow.sharh) return [h("span", { class: "quran" }, walk(el))];
      if (tag === "شرح") {
        Object.assign(flow, { sharh: true, opens: true });
        const said = walk(el);
        flow.sharh = false;
        return said;
      }
      if (tag === "سند") return [h("span", { class: "sanad" }, walk(el))];
      if (tag === "حديث") {
        const kids = Array.from(el.childNodes);
        const at = kids.findIndex(holdsMatn);
        if (at <= 0) return [h("span", { class: "hadith" }, walk(el))];
        const first = kids.slice(0, at);
        const rest = kids.slice(at);
        const wrap = (nodes: Node[]): (VNode | string)[] => walk({ childNodes: nodes } as unknown as Node);
        return [h("span", { class: "hadith" }, [h("span", { class: "isnad" }, wrap(first)), ...wrap(rest)])];
      }
      return walk(el);
    }

    function render(): (VNode | string)[] {
      if (props.content === null || props.content === "") return [];
      const content = putMarks(props.content, props.marks);
      if (!content.includes("<")) return written(content);
      const doc = new DOMParser().parseFromString(`<r>${content}</r>`, "text/xml");
      if (doc.getElementsByTagName("parsererror").length > 0) return written(content.replace(/<[^>]*>/g, ""));
      sayings = new Set();
      if (props.passages.length > 0) {
        for (const e of Array.from(doc.documentElement.getElementsByTagName("*"))) {
          if (PASSAGE_TAGS.has(e.tagName)) for (const id of linksOf(e)) if (props.passages.includes(id)) sayings.add(id);
        }
      }
      paragraphs(doc);
      flow = { begun: false, broken: false, opens: true, sharh: false, line: false, last: lastWords(doc.documentElement) };
      return walk(doc.documentElement);
    }

    return () =>
      // the books' own digits drawn as the app's, copied as stored (src/text.ts); the popover's own words are the app's
      h("div", { class: ["text", { reading: props.reader }], dir: "rtl", "data-digits": "book", onMeaning: asked }, [
        ...render(),
        !popped.value ? null : h(
          "div",
          { ref: pop, popover: "auto", class: "term-pop", dir: "rtl", "data-digits": "app", onToggle: toggled },
          [
            h("div", { class: "term-body" }, [
              h("strong", { "data-digits": "book" }, entry.value.title),
              entry.value.busy ? h("p", { class: "muted" }, "جارٍ التحميل…") : null,
              entry.value.link
                ? h("div", { class: "person" }, [
                    h("p", { class: "small" }, entry.value.failed ? "تعذّرت قراءة المواضع." : entry.value.places ? `يرد في ${num(entry.value.places)} موضعًا من الكتب.` : "لا مواضع مسجّلة."),
                    h(
                      "a",
                      {
                        href: "#" + (entry.value.link ?? "/reference/indexes"),
                        class: "open",
                        onClick: (ev: Event) => {
                          ev.preventDefault();
                          pop.value?.hidePopover();
                          open(entry.value.link ?? "/reference/indexes");
                        },
                      },
                      "كل المواضع في الفهرس ›",
                    ),
                  ])
                : null,
              !entry.value.busy && !entry.value.link && entry.value.texts.length === 0
                ? h("p", { class: "muted" }, entry.value.failed ? "تعذّرت قراءة الشرح." : "لا شرح لهذا اللفظ.")
                : null,
              ...entry.value.texts.map((t) =>
                h("div", { class: "entry", key: t.id }, [
                  // its book, part and page: the passage in its card on hover, the book there on a click
                  t.book_id > 0
                    ? h(ReferenceLink, {
                        node: t.id,
                        links: t.links,
                        book: t.book_title,
                        part: t.part,
                        page: t.page,
                        class: "entry-ref",
                        "data-robotframework-id": "term-ref",
                      })
                    : null,
                  h("div", { class: "entry-text", "data-digits": "book" }, plainLines(t.content ?? "")),
                ]),
              ),
            ]),
          ],
        ),
      ]);
  },
});
</script>

<style>
.text {
  font-family: var(--text-font);
  line-height: 2.1;
  font-size: 1.3rem;
  white-space: pre-line;
  margin: 0.25rem 0;
  text-align: justify;
  /* how far the ground of a matn or a passage reaches past its letters */
  --ground-edge: 0.3rem;
}
/* the room for it at the lines' two ends: the ground stays in the text's column */
.text:has(.matn, .passage) {
  padding-inline: var(--ground-edge);
}
.text.reading {
  font-size: var(--reader-size);
  line-height: 2.2;
}
/* the space between two paragraphs of the source */
.text .par {
  display: block;
  height: 0.45em;
}
/* the words of the hadith a commentary explains */
.text .said {
  font-weight: 700;
}
/* the words of the Quran in a commentary, among the author's own */
.text .quran {
  color: var(--good);
}
.text .poem {
  display: block;
  margin-block: 0.3em;
}
.text .bayt {
  display: block;
  text-align: center;
}
/* the two halves side by side, or one under the other where they do not fit */
.text .shatr {
  display: inline-block;
  width: max(46%, 11em);
  max-width: 100%;
  vertical-align: top;
}
.text .shatr.alone {
  width: auto;
}
.text .notes {
  display: block;
  margin-top: 0.8em;
  padding-top: 0.4em;
  border-top: 1px solid var(--border);
  color: var(--text-2);
  font-size: 0.8em;
  line-height: 1.9;
}
.text .note-line {
  display: block;
}
.text .note-no {
  color: var(--accent);
  user-select: none;
}
.text .note-at {
  font-size: 0.65em;
  line-height: 0;
  margin-inline: 0.15em;
  cursor: help;
}
.text .hadith {
  display: inline;
}
.text .isnad {
  display: inline;
  color: var(--text-2);
  font-size: 0.86em;
}
.text .isnad::after {
  content: "\A";
  white-space: pre;
}
.text .matn {
  background: var(--matn-bg);
  border-radius: 6px;
  /* past the letters by a shadow, not by a padding: WebKit repeats a cloned padding on every line but does not count it
     when it breaks and justifies them, so each line was drawn 8 px (in a matn within a matn 16) out of the column */
  padding: 0.15rem 0;
  margin-inline: var(--ground-edge);
  box-shadow: var(--ground-edge) 0 0 var(--matn-bg), calc(-1 * var(--ground-edge)) 0 0 var(--matn-bg);
  box-decoration-break: clone;
  -webkit-box-decoration-break: clone;
}
/* a matn within a matn stands on the ground of the outer one */
.text .matn .matn {
  margin-inline: 0;
  box-shadow: none;
}
.text .br {
  unicode-bidi: embed;
  direction: rtl;
}
.text .sigha {
  color: var(--formula);
}
.text .who {
  color: var(--accent);
  border-bottom: 1px dotted var(--accent);
}
/* the narrator's grade before his name, the dot of the chain tree, at the height of the text's larger letters */
.text .gdot.who-dot {
  vertical-align: 0.15rem;
}
.text .who.companion {
  font-weight: 700;
}
.text .who:hover,
.text .who[data-held] {
  text-decoration: none;
  background: var(--accent-soft);
}
.text .term {
  cursor: pointer;
  border-bottom: 1px dotted var(--muted);
}
.text .term:hover {
  background: var(--accent-soft);
}
/* a panel beside the text folded, and this word came under a pointer at rest (still.ts) */
.text .who[data-under],
.text .term[data-under] {
  background: none;
}
/* a scholar's saying opened from its reference: the passage, marked in red, framed so that
   it reads in light and dark alike */
.text .passage {
  --ground-edge: 0.15em;
  background: var(--passage-bg);
  box-shadow: inset 0 -2px 0 var(--passage-line), var(--ground-edge) 0 0 var(--passage-bg), calc(-1 * var(--ground-edge)) 0 0 var(--passage-bg);
  border-radius: 4px;
  margin-inline: var(--ground-edge);
  box-decoration-break: clone;
  -webkit-box-decoration-break: clone;
}
/* a matn marked as a passage (a service text's passage on a hadith): the passage's mark, not the matn's own ground
   over it */
.text .passage > .matn {
  background: none;
  padding: 0;
  margin-inline: 0;
  box-shadow: none;
}
/* a quoted hadith's role (الأصل، المخالف، …): a small label before it, as a page mark is, in the accent for the hadith
   discussed and the abrogating, in the warning colour for the other side */
.text .role-tag {
  display: inline-block;
  font-family: var(--ui-font);
  font-size: 0.7em;
  line-height: 1.6;
  vertical-align: middle;
  padding: 0 0.55em;
  margin-inline-end: 0.3em;
  border-radius: 999px;
  border: 1px solid currentColor;
  user-select: none;
}
.text .role-tag.main {
  color: var(--accent);
}
.text .role-tag.other {
  color: var(--warn);
}
.text mark {
  background: var(--mark);
  color: inherit;
  border-radius: 4px;
  padding: 0 0.1em;
}
.text .pg {
  display: inline-block;
  width: max-content;
  text-align: center;
  font-family: var(--ui-font);
  font-size: 0.6em;
  line-height: 1.6;
  vertical-align: middle;
  padding: 0 0.5em;
  margin-inline: 0.3em;
  border-radius: 999px;
  background: var(--surface-2);
  color: var(--muted);
  border: 1px solid var(--border);
  user-select: none;
}
/* the word's explanation (a gharib entry, an ayah's tafsir, an index entry): a popover placed by script beside the word
   (src/popover.ts), a card of the theme of a reading width, and a long text scrolls in it instead of running down the
   page as a strip */
.term-pop {
  inset: auto;
  margin: 0;
  padding: 0.75rem 1rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
.term-pop .term-body {
  width: min(32rem, 80vw);
  max-height: min(26rem, 60vh);
  overflow-y: auto;
  overscroll-behavior: contain;
  font-family: var(--text-font);
  font-size: 1.15rem;
  line-height: 1.9;
  text-align: justify;
}
.term-pop .term-body > strong {
  display: block;
  color: var(--accent);
  font-size: 1.25rem;
  margin-bottom: 0.2rem;
}
.term-pop .entry .entry-ref {
  display: block;
  font-family: var(--ui-font);
  font-size: 0.85rem;
}
.term-pop .small {
  font-size: 0.9rem;
  font-family: var(--ui-font);
  margin: 0.1rem 0;
}
.term-pop .open {
  font-family: var(--ui-font);
  font-size: 0.9rem;
}
.term-pop .entry {
  margin-top: 0.4rem;
  padding-top: 0.4rem;
  border-top: 1px solid var(--border);
}
</style>
