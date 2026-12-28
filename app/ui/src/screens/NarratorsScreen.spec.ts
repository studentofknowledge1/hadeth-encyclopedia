import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen } from "../test-helpers";
import { forgetNames } from "../names";
import { ar, num } from "../prefs";
import { activeTab, pathOf, resetTabs } from "../tabs";
import { multi } from "../multiSearch";
import NarratorsScreen from "./NarratorsScreen.vue";

/** The calls but the views'. */
const call = vi.fn();
/** GET /v1/views/{name}: (name, params). */
const view = vi.fn();
/** GET /v1/narrators: every narrator. */
const everyone = vi.fn();
/** A narrator of that list: the name he is known by, his lineage (the same when not given) and what else he is called. */
const listed = (id: number, short_name: string, name = short_name, called: string[] = [], hadiths_count = 0) =>
  ({ id, name, short_name, called, hadiths_count });
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string, params: { name?: string }) => 
    (path === "/v1/views/{name}" ? view(params.name, params)
    : path === "/v1/narrators" ? everyone()
    // a test that says nothing of the mentions has none
    : path === MENTIONS ? Promise.resolve(call(path, params)).then((v: unknown) => (Array.isArray(v) || v === undefined ? { mentioned: [], others: [] } : v))
    : call(path, params)),
}));

const NARRATOR = "/v1/narrators/{id}";
const SAYINGS = "/v1/narrators/{id}/sayings/by-critic";
const RELATIONS = "/v1/narrators/{id}/relations/by-type";
const NAMES = "/v1/narrators/names";
const GRADES = "/v1/narrators/grades";
const BOOKS = "/v1/narrators/{id}/books";
const BOOK_HADITHS = "/v1/narrators/{id}/books/{book}/hadiths";
const MENTIONS = "/v1/narrators/{id}/mentions";
const TEXTS = "/v1/nodes/texts";
const HADITHS_FROM = "/v1/narrators/{id}/teachers/{teacher}/hadiths";
const FORMS_FROM = "/v1/narrators/{id}/teachers/{teacher}/hadiths/forms";
const BIOGRAPHY = "/v1/narrators/{id}/biography/entries";
const FORMS = "/v1/narrators/{id}/name-forms/summed";
const PAIRS = "/v1/narrators/{id}/relations/pairs";
const WITH = "/v1/narrators/{id}/relations/with/{other}";

/** A reference of a saying: a node of a book at a part and page. */
const ref = (node_id: number, book_title: string, part: number, page: number, link_ids: number[] = [], hadith_number: string | null = null) =>
  ({ node_id, book_id: 1, book_title, part, page, hadith_number, link_ids });
/** A critic's group of sayings as /v1/narrators/{id}/sayings/by-critic gives it. */
const group = (names: string[], sayings: { say_ids: number[]; text: string | null; refs?: ReturnType<typeof ref>[] }[], inferred: "book" | "text" | null = null) =>
  ({ critic_ids: [], names, narrator_ids: names.map(() => null), inferred, sayings: sayings.map((s) => ({ sort: 1, refs: [], ...s })) });
/** A second narrator a classification's saying names. */
const related = (say_id: number, narrator_id: number, name: string, is_teacher = true, reserve: string | null = null) =>
  ({ say_id, narrator_id, name, is_teacher, reserve });
/** A classification as /v1/narrators/{id}/relations/by-type gives it. */
const classification = (type_id: number, name: string, groups: ReturnType<typeof group>[], narrators: ReturnType<typeof related>[] = []) =>
  ({ type_id, name, groups, narrators });

describe("NarratorsScreen", () => {
  beforeEach(() => {
    call.mockReset();
    view.mockReset();
    window.location.hash = "#/narrators";
    forgetNames();
    view.mockResolvedValue({ total: 0, rows: [] });
    everyone.mockReset().mockResolvedValue([listed(1, "أبو بكر"), listed(2, "عمر"), listed(3, "عثمان")]);
  });

  const narrator = (id: number, name: string) => ({ id, name, short_name: name, book_ids: [] });

  /** Answers each call when `release` is called with its path and id (in any order). */
  function held() {
    const waiting = new Map<string, () => void>();
    call.mockImplementation((path: string, { id }: { id?: number } = {}) => {
      const answer = (): unknown => {
        switch (path) {
          case NARRATOR:
            return narrator(Number(id), id === 1 ? "أبو بكر" : "عمر");
          case SAYINGS:
            return [group(["يحيى بن معين"], [{ say_ids: [Number(id)], text: "ثقة" }])];
          case RELATIONS:
            return id === 1 ? [classification(3, "الإرسال", [group(["أبو حاتم"], [{ say_ids: [1], text: "أرسل" }])])] : [];
          case NAMES:
            return [{ id: 2, name: "عمر" }, { id: 3, name: "عثمان" }];
          default:
            return [];
        }
      };
      return new Promise((resolve) => waiting.set(`${path} ${String(id)}`, () => resolve(answer())));
    });
    return (key: string) => waiting.get(key)?.();
  }

  it("lists every narrator", async () => {
    const w = await mountScreen(NarratorsScreen);
    expect(everyone).toHaveBeenCalledTimes(1);
    expect(w.find(byId("narrators-count")).text()).toBe("3");
  });

  it("finds a narrator by the name he is known by and by what the chains call him, the likeliest first", async () => {
    // «الشعبي» found «غير الشعبي» and not him: only the lineage was looked in
    everyone.mockResolvedValue([
      listed(4, "غير الشعبي"),
      listed(5, "الشعبي"),
      listed(3071, "الشعبي", "عامر بن شراحيل ، وقيل : ابن عبد الله", ["أبو عمرو", "عامر", "عامر الشعبي"], 7834),
      listed(5917, "الزهري", "محمد بن مسلم بن عبيد الله", ["ابن شهاب"], 13474),
    ]);
    vi.resetModules();
    const w = await mountScreen((await import("./NarratorsScreen.vue")).default);
    const found = async (typed: string) => {
      await w.find(byId("narrators-filter")).setValue(typed);
      return w.findAll(byId("narrators-row")).map((a) => Number(a.attributes("href")?.split("/").at(-1)));
    };
    expect(await found("الشعبي")).toEqual([3071, 5, 4]);
    expect(await found("عامر بن شراحيل")).toEqual([3071]);
    // his lineage under the name he is known by, whole on hover
    const row = w.find(byId("narrators-row"));
    expect(row.find(".known").text()).toBe("الشعبي");
    expect(row.find(".lineage").text()).toBe("عامر بن شراحيل ، وقيل : ابن عبد الله");
    expect(row.attributes("href")).toMatch(/^#\/narrator\/\d+$/);
    expect(await found("ابن شهاب")).toEqual([5917]);
    // a name that is all there is of him is said once
    expect((await found("غير"))).toEqual([4]);
    expect(w.find(byId("narrators-row")).find(".lineage").exists()).toBe(false);
  });

  it("filters the names as typed", async () => {
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrators-filter")).setValue("عم");
    expect(w.find(byId("narrators-count")).text()).toBe("1");
    expect(w.text()).toContain("عمر");
  });

  it("puts the cursor in the names' box when the list opens alone, not over a narrator shown", async () => {
    resetTabs("/narrators");
    const w = mount(NarratorsScreen, { attachTo: document.body });
    await flushPromises();
    expect(document.activeElement).toBe(w.find(byId("narrators-filter")).element);
    w.unmount();
    (document.activeElement as HTMLElement | null)?.blur();
    call.mockImplementation((path: string, { id }: { id?: number } = {}) => Promise.resolve(path === NARRATOR ? narrator(Number(id), "عمر") : []));
    resetTabs("/narrator/2");
    const one = mount(NarratorsScreen, { attachTo: document.body });
    await flushPromises();
    expect(document.activeElement).not.toBe(one.find(byId("narrators-filter")).element);
    one.unmount();
  });

  it("shows no panel until a narrator is chosen", async () => {
    const w = await mountScreen(NarratorsScreen);
    expect(w.find(byId("narrator-panel")).exists()).toBe(false);
  });

  it("adds the narrator shown to the multi search of بحث نصي, which it opens", async () => {
    multi.narrators = [{ id: 3, name: "عثمان" }];
    multi.pending = false;
    call.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      Promise.resolve(path === NARRATOR ? { ...narrator(Number(id), "عمر بن الخطاب"), name: "عمر بن الخطاب بن نفيل", hadiths_count: 5 } : []));
    window.location.hash = "#/narrator/2";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-to-search")).trigger("click");
    await flushPromises();
    expect(multi.narrators).toEqual([{ id: 3, name: "عثمان" }, { id: 2, name: "عمر بن الخطاب" }]);
    expect(multi.pending).toBe(true);
    expect(pathOf(activeTab())).toBe("/search");
    multi.narrators = [];
    multi.pending = false;
  });

  it("shows the narrator asked last, whatever order the answers come in", async () => {
    const release = held();
    view.mockResolvedValue({ total: 0, rows: [] });
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    window.location.hash = "#/narrator/2";
    await flushPromises();
    release(`${NARRATOR} 2`);
    await flushPromises();
    release(`${NARRATOR} 1`);
    await flushPromises();
    expect(w.find(byId("narrator-name")).text()).toBe("عمر");
  });

  it("shows the classifications by type, each saying under its critic with its references and the narrators it names", async () => {
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "الأعمش")
        : path === RELATIONS ? [
          classification(3, "الإرسال", [
            group(["أبو حاتم الرازي"], [
              { say_ids: [1], text: "لم يسمع من أنس", refs: [ref(10, "تهذيب الكمال", 12, 76, [49])] },
              { say_ids: [2, 5], text: "لم يسمع من ابن أبي أوفى" },
            ]),
            group([], [{ say_ids: [3], text: "أرسل" }]),
          ], [related(1, 822, "أنس بن مالك"), related(2, 3535, "عبد الله بن أبي أوفى"), related(5, 3535, "عبد الله بن أبي أوفى"),
            related(5, 4458, "عكرمة", false)]),
          classification(2, "الاختلاط", [group(["أحمد"], [{ say_ids: [4], text: "سمع منه قبل أن يختلط" }])],
            [related(4, 2779, "شعبة", true, "قبل الاختلاط")]),
        ]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    // the tab: its new name, and the texts it shows
    expect(w.find(byId("narrator-tab-relations")).text()).toContain("تصنيفات خاصة");
    expect(w.find(byId("narrator-tab-relations")).text()).toContain(num(4));
    await w.find(byId("narrator-tab-relations")).trigger("click");
    expect(w.findAll(byId("narrator-class-name")).map((h) => h.text())).toEqual(["الإرسال", "الاختلاط"]);
    expect(w.findAll(byId("narrator-class-index")).map((b) => b.text())).toEqual([`الإرسال ${num(3)}`, `الاختلاط ${num(1)}`]);
    const irsal = w.findAll(byId("narrator-class"))[0];
    expect(irsal.findAll(byId("narrator-critic-name")).map((c) => c.text())).toEqual(["أبو حاتم الرازي", "قائل غير معيَّن"]);
    // a saying's reference opens the book at its passage
    const r = irsal.find(byId("narrator-saying-ref"));
    expect(r.text()).toBe(`تهذيب الكمال ${ar("12")}/${ar("76")}`);
    expect(r.attributes("href")).toBe("#/node/10/49");
    // the narrators a saying names: «عن» the upper side, «مع» the others, each once
    const lines = irsal.findAll(byId("narrator-class-related")).map((l) => l.findAll(".related-part").map((p) => p.text()));
    expect(lines).toEqual([["عن: أنس بن مالك"], ["عن: عبد الله بن أبي أوفى", "مع: عكرمة"]]);
    expect(irsal.find(byId("narrator-class-narrator")).attributes("href")).toBe("#/narrator/822");
    // a saying that names nobody has no line
    expect(irsal.findAll(byId("narrator-saying"))[2].find(byId("narrator-class-related")).exists()).toBe(false);
    // when he heard, on «الاختلاط»
    expect(w.findAll(byId("narrator-class"))[1].find(byId("narrator-class-related")).text()).toContain("مع: شعبة (قبل الاختلاط)");
    expect(call.mock.calls.some(([p]) => p === NAMES)).toBe(false);
  });

  it("says when a narrator has no classification", async () => {
    call.mockImplementation((path: string) => Promise.resolve(path === NARRATOR ? narrator(2, "عمر") : []));
    window.location.hash = "#/narrator/2";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-relations")).trigger("click");
    expect(w.text()).toContain("لا تصنيفات مسجّلة.");
    expect(w.find(byId("narrator-class-index")).exists()).toBe(false);
  });

  it("shows «بلد الرحلة» and «تاريخ الرحلة» in «الترجمة», the record's commas and spaces tidied, none when empty", async () => {
    const fieldsOf = async (journey_city: string | null, journey_date: string | null) => {
      call.mockImplementation((path: string) =>
        Promise.resolve(path === NARRATOR ? { ...narrator(3, "آدم بن أبي إياس"), living_city: "عسقلان", kinship: "ابنه عبيد", journey_city, journey_date } : []),
      );
      window.location.hash = "#/narrator/3";
      const w = await mountScreen(NarratorsScreen);
      const dl = w.find(byId("narrator-fields"));
      const labels = dl.findAll("dt").map((d) => d.text());
      return new Map(labels.map((l, i) => [l, dl.findAll("dd")[i].text()]));
    };
    // Adam's journey as the record writes it; a date in the digits setting, its «:» spaced as written
    let f = await fieldsOf("الكوفة ,  والبصرة ,  والحجاز , ومصر , والشام", "بغداد : 212 هـ");
    expect(f.get("بلد الرحلة")).toBe("الكوفة، والبصرة، والحجاز، ومصر، والشام");
    expect(f.get("تاريخ الرحلة")).toBe(ar("بغداد: 212 هـ"));
    // after the cities, before the kinship
    const keys = [...f.keys()];
    expect(keys.slice(keys.indexOf("مدينة الإقامة"), keys.indexOf("صلة القرابة") + 1))
      .toEqual(["مدينة الإقامة", "بلد الرحلة", "تاريخ الرحلة", "صلة القرابة"]);
    // empty items, a line break, a trailing comma and a vowel mark left before a word
    f = await fieldsOf("بغداد ، دمشق ، \r\n، نيسابور ،،ِخراسان ،", "دمشق : 592 هـ ، أو : 593 هـ ،");
    expect(f.get("بلد الرحلة")).toBe("بغداد، دمشق، نيسابور، خراسان");
    expect(f.get("تاريخ الرحلة")).toBe(ar("دمشق: 592 هـ، أو: 593 هـ"));
    // none when the record has none
    f = await fieldsOf("", null);
    expect(f.has("بلد الرحلة")).toBe(false);
    expect(f.has("تاريخ الرحلة")).toBe(false);
  });

  it("shows each biography entry with its book, part and page opening the book at the entry, in the order given", async () => {
    const entry = (node_id: number, book_title: string, part: number | null, page: number | null, year: number | null) =>
      ({ source: { ...ref(node_id, book_title, 0, 0), part, page }, author_death_year: year, content: `نص ${node_id}` });
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "الأعمش")
        : path === BIOGRAPHY ? [
          entry(695572, "الجرح والتعديل لابن أبي حاتم", 4, 146, 327),
          entry(446184, "تهذيب الكمال", 12, 76, 742),
          entry(939186, "بلا سنة", null, null, null),
        ]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-biography")).trigger("click");
    const entries = w.findAll(byId("narrator-biography"));
    expect(entries.map((e) => e.attributes("data-node"))).toEqual(["695572", "446184", "939186"]);
    const refs = w.findAll(byId("narrator-biography-ref"));
    // cited as a saying's reference, in the digits setting; an entry with no part and page by its book alone
    expect(refs.map((r) => r.text())).toEqual([`الجرح والتعديل لابن أبي حاتم ${ar("4")}/${ar("146")}`, `تهذيب الكمال ${ar("12")}/${ar("76")}`, "بلا سنة"]);
    expect(refs[0].attributes("href")).toBe("#/node/695572");
    // the author's death, the order's key; none where the data gives none
    expect(entries[0].find(".bio-died").text()).toBe(`ت\u00a0${ar("327")}\u00a0هـ`);
    expect(entries[2].find(".bio-died").exists()).toBe(false);
    // the text is still shown
    expect(entries[1].text()).toContain("نص 446184");
    // the reference opens the book at the entry in a new tab
    await refs[1].trigger("click");
    expect(pathOf(activeTab())).toBe("/node/446184");
  });

  it("shows each form of the name once with its counts summed, «صور الورود»", async () => {
    const shape = (s: string, frequency: number) => ({ shape: s, frequency });
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "الأعمش")
        : path === FORMS ? [
          { form_text_id: 14251, text: "الأعمش", frequency: 10718,
            shapes: [shape("الأعمش", 10537), shape("والأعمش", 173), shape("للأعمش", 7), shape("الأعمش ح", 1)] },
          { form_text_id: 14250, text: "الأشعث", frequency: 1, shapes: [shape("الأشعث", 1)] },
        ]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    expect(w.find(byId("narrator-tab-forms")).text()).toBe("صور الورود");
    await w.find(byId("narrator-tab-forms")).trigger("click");
    expect(w.findAll(byId("narrator-form-text")).map((f) => f.text())).toEqual(["الأعمش", "الأشعث"]);
    const counts = w.findAll(byId("narrator-form-count"));
    expect(counts.map((c) => c.text())).toEqual([num(10718), num(1)]);
    // the shapes a count sums, on hover (none for a form of one shape), and what it opens
    const opens = "الأحاديث التي ورد فيها اسمه بهذه الصورة";
    expect(counts[0].attributes("title")).toBe(`منها: الأعمش ${num(10537)}، والأعمش ${num(173)}، للأعمش ${num(7)}، الأعمش ح ${num(1)}\n${opens}`);
    expect(counts[1].attributes("title")).toBe(opens);
  });

  it("opens a form's count on the hadiths where his name has the form, under its row", async () => {
    const FORM_HADITHS = "/v1/narrators/{id}/name-forms/{form}/hadiths";
    const text = (id: number) => ({ id, book_id: 1, book_title: "صحيح البخاري", tarf: null, number: String(id), content: `حدثنا <راوي ربط="1">الأعمش ، </راوي> عن الأعمش آخر ${id}` });
    call.mockImplementation((path: string, params: { ids?: string; form?: number }) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "الأعمش")
        : path === FORMS ? [
          { form_text_id: 14251, text: "الأعمش", frequency: 4, shapes: [{ shape: "الأعمش", frequency: 4 }] },
          { form_text_id: 14254, text: "سليمان", frequency: 2, shapes: [{ shape: "سليمان", frequency: 2 }] },
          { form_text_id: 14261, text: "سليمان بن مهران وهو الأعمش", frequency: 1, shapes: [{ shape: "سليمان بن مهران وهو الأعمش", frequency: 1 }] },
        ]
        : path === FORM_HADITHS ? (params.form === 14251 ? [30, 31, 33] : params.form === 14254 ? [40, 41] : [])
        : path === TEXTS ? String(params.ids).split(",").map(Number).map(text)
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-forms")).trigger("click");
    // nothing of a form is asked before it is opened
    expect(call.mock.calls.some(([p]) => p === FORM_HADITHS || p === TEXTS)).toBe(false);
    const counts = w.findAll(byId("narrator-form-count"));
    await counts[0].trigger("click");
    await flushPromises();
    expect(counts[0].attributes("aria-expanded")).toBe("true");
    expect(call).toHaveBeenCalledWith(FORM_HADITHS, { id: 1, form: 14251 });
    const opened = w.find(byId("narrator-form-hadiths"));
    // the hadiths each once, a link to the reader; counted 4 times in 3 hadiths: said so
    expect(opened.find(byId("nodes-total")).text()).toBe(num(3));
    expect(opened.findAll(byId("nodes-item")).map((i) => i.attributes("href"))).toEqual(["#/node/30", "#/node/31", "#/node/33"]);
    expect(opened.find(byId("narrator-form-note")).text()).toContain(`${num(4)} مرة في ${num(3)} حديثًا`);
    // the form marked in each extract
    expect(opened.findAll(`${byId("nodes-item")} mark`).map((m) => m.text())).toEqual(["الأعمش", "الأعمش", "الأعمش"]);
    // as many hadiths as the count: no note; a form in no text: said so
    await counts[1].trigger("click");
    await flushPromises();
    expect(w.findAll(byId("narrator-form-hadiths"))[1].find(byId("narrator-form-note")).exists()).toBe(false);
    await counts[2].trigger("click");
    await flushPromises();
    expect(w.findAll(byId("narrator-form-hadiths"))[2].text()).toContain("لم يرد اسمه بهذه الصورة في نصوص الأحاديث المعلَّمة.");
    // closed and opened again: the ids are not asked a second time
    await counts[0].trigger("click");
    expect(counts[0].attributes("aria-expanded")).toBe("false");
    await counts[0].trigger("click");
    await flushPromises();
    expect(call.mock.calls.filter(([p, q]) => p === FORM_HADITHS && (q as { form: number }).form === 14251)).toHaveLength(1);
  });

  it("says when a narrator has no form of his name", async () => {
    call.mockImplementation((path: string) => Promise.resolve(path === NARRATOR ? narrator(2, "عمر") : []));
    window.location.hash = "#/narrator/2";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-forms")).trigger("click");
    expect(w.text()).toContain("لا صور مسجّلة لاسمه.");
  });

  it("shows the sayings under their critics, each text with its references, and its filter leaves none behind", async () => {
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "أبو بكر")
        : path === SAYINGS ? [
          group(["أبو حاتم الرازي", "أحمد بن حنبل"], [{ say_ids: [1], text: "ثقة يدلس", refs: [ref(10, "تهذيب الكمال", 2, 301, [49003698])] }]),
          group(["الدارقطني"], [
            { say_ids: [2, 4], text: "متروك", refs: [ref(11, "لسان الميزان", 2, 483, [7]), ref(12, "مسند البزار", 14, 61, [], "7512")] },
            { say_ids: [3], text: "روى عن جابر" },
          ]),
          group(["ابن حجر"], [{ say_ids: [5], text: "صدوق", refs: [ref(13, "تقريب التهذيب", 1, 448, [8])] }], "book"),
          group([], [{ say_ids: [6], text: "لا يعرف" }]),
        ]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-sayings")).trigger("click");
    const names = () => w.findAll(byId("narrator-critic-name")).map((c) => c.text());
    expect(names()).toEqual(["أبو حاتم الرازي، أحمد بن حنبل", "الدارقطني", "ابن حجر", "قائل غير معيَّن"]);
    // the count is of the texts shown, a text quoted by two books once
    expect(w.find(byId("narrator-tab-sayings")).text()).toContain(num(5));
    const critics = w.findAll(byId("narrator-critic"));
    expect(critics[1].findAll(byId("narrator-saying"))).toHaveLength(2);
    const refs = critics[1].findAll(byId("narrator-saying-ref"));
    expect(refs.map((r) => r.text())).toEqual([`لسان الميزان ${ar("2")}/${ar("483")}`, `مسند البزار ${ar("14")}/${ar("61")} برقم ${ar("7512")}`]);
    // a reference opens its node with the saying's passages; one without a link opens the node only
    expect(refs[0].attributes("href")).toBe("#/node/11/7");
    expect(refs[1].attributes("href")).toBe("#/node/12");
    // a name the program found is marked so, a name the data gives is not
    expect(critics[2].find(byId("narrator-critic-inferred")).attributes("title")).toContain("مؤلف الكتاب");
    expect(critics[1].find(byId("narrator-critic-inferred")).exists()).toBe(false);
    await w.find('input[aria-label="ابحث في الأقوال"]').setValue("جابر");
    expect(w.findAll(byId("narrator-saying")).map((s) => s.find("p").text())).toEqual(["روى عن جابر"]);
    expect(names()).toEqual(["الدارقطني"]);
    expect(w.find(byId("no-match")).exists()).toBe(false);
    await w.find('input[aria-label="ابحث في الأقوال"]').setValue("عطاء");
    expect(w.findAll(byId("narrator-saying"))).toHaveLength(0);
    // a list its filter empties says so, and not that he has no sayings
    expect(w.find(byId("no-match")).text()).toBe("لا نتائج تطابق «عطاء».");
    expect(w.text()).not.toContain("لا أقوال مسجّلة");
  });

  it("says a list is loading, not that it is empty", async () => {
    const release = held();
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    release(`${NARRATOR} 1`);
    await flushPromises();
    await w.find(byId("narrator-tab-sayings")).trigger("click");
    expect(w.text()).toContain("جارٍ التحميل");
    expect(w.text()).not.toContain("لا أقوال مسجّلة");
    release(`${SAYINGS} 1`);
    await flushPromises();
    expect(w.text()).not.toContain("جارٍ التحميل");
  });

  it("colours each teacher by his grade and gives Ibn Hajar's words, asked for the whole list in one call", async () => {
    view.mockImplementation((name: string) =>
      Promise.resolve(
        name === "RawiShyoukhSP"
          ? { total: 2, rows: [[2, "عمر", "", "", "23 هـ", "", 5, "عمر"], [3, "عثمان", "", "", "35 هـ ، أو 36هـ", "", 2, "عثمان"]] }
          : { total: 0, rows: [] },
      ),
    );
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "أبو بكر")
        : path === GRADES ? [{ id: 2, grade: { grade: "companion", rank: 1, by: "ibn_hajar", from: null }, rank_ibn_hajar: "صحابي جليل" }]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    const dots = w.findAll(`${byId("narrator-teachers")} .gdot`);
    expect(dots.map((d) => d.attributes("data-grade"))).toEqual(["companion", "none"]);
    // Ibn Hajar's words beside each name, whole on hover; none for a teacher the answer has no words for
    const words = w.findAll(`${byId("narrator-teachers")} ${byId("narrator-person-words")}`);
    expect(words.map((x) => x.text())).toEqual(["صحابي جليل", ""]);
    expect(words.map((x) => x.attributes("title"))).toEqual(["صحابي جليل", undefined]);
    // a death year keeps «ت», the year and «هـ» together; a list of variants wraps only at its commas
    const deaths = w.findAll(`${byId("narrator-teachers")} .died`);
    expect(deaths.map((x) => x.text())).toEqual([`ت\u00a0${ar("23")}\u00a0هـ`, `ت\u00a0${ar("35")}\u00a0هـ ، أو ${ar("36")}هـ`]);
    expect(call.mock.calls.filter(([p]) => p === GRADES)).toEqual([[GRADES, { ids: "2,3" }]]);
    expect(view).toHaveBeenCalledWith("RawiShyoukhSP", { name: "RawiShyoukhSP", p1: 1, limit: 2000 });
  });

  it("gives each teacher's الشهرة and الكنية after his name and his الطبقة, and finds him by them", async () => {
    // the view's columns: ID, Name, EsmShuhra, Kunia, DeathYear, Tabaqa, HadithsCount, AbbName
    view.mockImplementation((name: string) =>
      Promise.resolve(
        name === "RawiShyoukhSP"
          ? {
              total: 4,
              rows: [
                [2, "ذكوان السمان", "الزيات", "أبو صالح", "", "الثالثة", 9, "ذكوان السمان"],
                [3, "عمرو بن مرة", "", "أبو عبد الرحمن ,  ويقال:   أبو عبد الله", "", "الخامسة .", 8, "عمرو بن مرة"],
                [4, "أبو إسحاق السبيعي", "أبو إسحاق", "أبو إسحاق", "", "الثالثة", 7, "أبو إسحاق السبيعي"],
                [5, "حصين بن جندب", "أبو ظبيان الجنبي", "أبو ظبيان", "", null, 6, "حصين بن جندب"],
              ],
            }
          : { total: 0, rows: [] },
      ),
    );
    call.mockImplementation((path: string) => Promise.resolve(path === NARRATOR ? narrator(1, "الأعمش") : []));
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    const rows = w.findAll(`${byId("narrator-teachers")} ${byId("narrator-person")}`);
    const aka = (i: number) => rows[i].find(byId("narrator-person-aka"));
    // his الشهرة then his الكنية, the record's commas written «، », none his name (or his شهرة) already says
    expect(aka(0).text()).toBe("الزيات، أبو صالح");
    expect(aka(1).text()).toBe("أبو عبد الرحمن، ويقال: أبو عبد الله");
    expect(aka(2).exists()).toBe(false);
    expect(aka(3).text()).toBe("أبو ظبيان الجنبي");
    expect(rows[0].find(".pname-line").attributes("title")).toBe("ذكوان السمان، الزيات، أبو صالح");
    // the طبقة in its own column, the record's final stop left out, empty when there is none
    const tabaqat = rows.map((r) => r.find(byId("narrator-person-tabaqa")).text());
    expect(tabaqat).toEqual(["الثالثة", "الخامسة", "الثالثة", ""]);
    expect(w.find(".people-head").text()).toContain("الطبقة");
    // found by his kunya as the chains name him
    await w.find(byId("narrator-people-filter")).setValue("أبو صالح");
    expect(w.findAll(`${byId("narrator-teachers")} .pname a`).map((a) => a.text())).toEqual(["ذكوان السمان"]);
  });

  it("tags a teacher's row with the classifications between them, a tag opening their sayings under the row", async () => {
    view.mockImplementation((name: string) =>
      Promise.resolve(
        name === "RawiShyoukhSP"
          ? { total: 2, rows: [[822, "أنس بن مالك", "", "أبو حمزة", "", "صحابي", 9, "أنس بن مالك"], [3, "عمر", "", "", "", "", 5, "عمر"]] }
          : { total: 0, rows: [] },
      ),
    );
    const irsal = classification(3, "الإرسال", [group(["المزي"], [
      { say_ids: [1], text: "وأنس بن مالك - ولم يثبت له سماع منه", refs: [ref(446184, "تهذيب الكمال", 12, 76, [48026943])] },
    ])], [related(1, 822, "أنس بن مالك")]);
    const tadlis = classification(5, "التدليس", [group(["أبو حاتم"], [{ say_ids: [2], text: "يدلس عن أنس" }])]);
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "الأعمش")
        : path === PAIRS ? [{ narrator_id: 822, types: [{ type_id: 3, name: "الإرسال" }, { type_id: 5, name: "التدليس" }] }]
        : path === WITH ? { as_first: [irsal, tadlis], as_second: [] }
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    const rows = w.findAll(`${byId("narrator-teachers")} ${byId("narrator-person")}`);
    // the tags, short, on Anas's row only; the type's whole name on hover; nothing of the sayings asked yet
    const tags = rows[0].findAll(byId("narrator-person-relation"));
    expect(tags.map((t) => t.text())).toEqual(["إرسال", "تدليس"]);
    expect(tags[0].attributes("title")).toContain("الإرسال");
    expect(rows[1].findAll(byId("narrator-person-relation"))).toHaveLength(0);
    expect(call.mock.calls.some(([p]) => p === WITH)).toBe(false);
    // a tag opens the type's sayings under the row, with their critic and reference
    await tags[0].trigger("click");
    await flushPromises();
    expect(call).toHaveBeenCalledWith(WITH, { id: 1, other: 822 });
    expect(tags[0].attributes("aria-expanded")).toBe("true");
    const panel = () => w.find(byId("narrator-person-relations"));
    expect(panel().find(".class-name").text()).toContain("الإرسال");
    expect(panel().find(".class-name").text()).toContain("بين الأعمش وأنس بن مالك");
    expect(panel().find(byId("narrator-critic-name")).text()).toBe("المزي");
    expect(panel().find(byId("narrator-saying")).text()).toContain("ولم يثبت له سماع منه");
    const r = panel().find(byId("narrator-saying-ref"));
    expect(r.text()).toBe(`تهذيب الكمال ${ar("12")}/${ar("76")}`);
    expect(r.attributes("href")).toBe("#/node/446184/48026943");
    // one side only: no line saying whose biography; no line of hearing outside «الاختلاط»
    expect(panel().find(byId("narrator-person-relation-side")).exists()).toBe(false);
    expect(panel().find(".related").exists()).toBe(false);
    // another tag takes its place, asked once; pressed again, it closes
    await tags[1].trigger("click");
    await flushPromises();
    expect(w.findAll(byId("narrator-person-relations"))).toHaveLength(1);
    expect(panel().find(byId("narrator-saying")).text()).toContain("يدلس عن أنس");
    expect(call.mock.calls.filter(([p]) => p === WITH)).toHaveLength(1);
    await tags[1].trigger("click");
    expect(panel().exists()).toBe(false);
  });

  it("gives both sides of a classification between two narrators, and who heard before the mixing", async () => {
    view.mockImplementation((name: string) =>
      Promise.resolve(name === "RawiTalamizSP" ? { total: 1, rows: [[2779, "شعبة", "", "", "", "", 9, "شعبة"]] } : { total: 0, rows: [] }));
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "سعيد")
        : path === PAIRS ? [{ narrator_id: 2779, types: [{ type_id: 2, name: "الاختلاط" }] }]
        : path === WITH ? {
          as_first: [classification(2, "الاختلاط", [group(["أحمد"], [{ say_ids: [3], text: "سمع منه شعبة قبل أن يختلط" }])],
            [related(3, 2779, "شعبة", true, "قبل الاختلاط")])],
          as_second: [classification(2, "الاختلاط", [group(["ابن معين"], [{ say_ids: [5], text: "قول في ترجمة شعبة" }])])],
        }
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-students")).trigger("click");
    const tag = w.find(byId("narrator-person-relation"));
    expect(tag.text()).toBe("اختلاط");
    await tag.trigger("click");
    await flushPromises();
    const panel = w.find(byId("narrator-person-relations"));
    // his rows' sayings, then the other's, each under whose biography they are
    expect(panel.findAll(byId("narrator-person-relation-side")).map((x) => x.text())).toEqual(["في ترجمة سعيد:", "في ترجمة شعبة:"]);
    expect(panel.findAll(byId("narrator-critic-name")).map((x) => x.text())).toEqual(["أحمد", "ابن معين"]);
    expect(panel.find(".related").text()).toBe("سمع منه شعبة قبل الاختلاط");
  });

  it("names «الروايات» by his hadiths and opens a book on his hadiths in it, each a link to the reader", async () => {
    const text = (id: number) => ({ id, book_id: 8, book_title: "مسند أحمد", tarf: null, number: String(id - 90), content: "حدثنا " + id });
    call.mockImplementation((path: string, params: { ids?: string; book?: number }) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "أبو بكر")
        : path === BOOKS ? [{ book_id: 1, title: "صحيح البخاري", hadith_count: 1 }, { book_id: 8, title: "مسند أحمد", hadith_count: 25 }]
        : path === BOOK_HADITHS ? (params.book === 8 ? Array.from({ length: 25 }, (_, i) => 100 + i) : [7])
        : path === TEXTS ? String(params.ids).split(",").map(Number).map(text)
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    const tab = w.find(byId("narrator-tab-books"));
    expect(tab.text()).toContain("الروايات");
    expect(tab.text()).toContain(num(26));
    await tab.trigger("click");
    expect(w.findAll(byId("narrator-book"))).toHaveLength(2);
    // nothing of a book is asked before it is opened
    expect(call.mock.calls.some(([p]) => p === BOOK_HADITHS || p === TEXTS)).toBe(false);
    const toggle = w.findAll(byId("narrator-book-toggle"))[1];
    await toggle.trigger("click");
    await flushPromises();
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(call).toHaveBeenCalledWith(BOOK_HADITHS, { id: 1, book: 8 });
    const items = w.findAll(`${byId("narrator-book-hadiths")} ${byId("nodes-item")}`);
    // a page of twenty, the others behind the pager; each a link to its hadith with its number, the book not repeated
    expect(items).toHaveLength(20);
    expect(items[0].attributes("href")).toBe("#/node/100");
    expect(items[0].text()).toContain(`حديث ${ar("10")}`);
    expect(items[0].text()).not.toContain("مسند أحمد");
    await w.find(`${byId("narrator-book-hadiths")} ${byId("pager-next")}`).trigger("click");
    await flushPromises();
    expect(w.findAll(`${byId("narrator-book-hadiths")} ${byId("nodes-item")}`)).toHaveLength(5);
    // closed and opened again: the ids are not asked a second time
    await toggle.trigger("click");
    expect(w.find(byId("narrator-book-hadiths")).exists()).toBe(false);
    await toggle.trigger("click");
    await flushPromises();
    expect(call.mock.calls.filter(([p]) => p === BOOK_HADITHS)).toHaveLength(1);
  });

  it("shows the hadiths that only mention him apart from «الروايات», in a tab of their own when there are some", async () => {
    const text = (id: number) => ({ id, book_id: 17, book_title: "سنن البيهقي الكبرى", tarf: null, number: String(id),
      content: `<متن>بداية المتن ثم كلام طويل من القصة قبل أن يأتي ذكره فقد زرنا يحيى أنا <راوي ربط="1">وابن أدهم</راوي> ${id}</متن>` });
    let mentioned: number[] = Array.from({ length: 23 }, (_, i) => 200 + i);
    call.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === NARRATOR ? { ...narrator(1, "ابن أدهم"), hadiths_count: 11 }
        : path === BOOKS ? [{ book_id: 17, title: "سنن البيهقي الكبرى", hadith_count: 11 }]
        : path === MENTIONS ? { mentioned: mentioned.map((node_id) => ({ node_id, kind: "mentioned" })), others: [{ node_id: 900, kind: "other_chain" }] }
        : path === TEXTS ? String(params.ids).split(",").map(Number).map(text)
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    // the header and «الروايات» give his hadiths (the chains'), the mentions are not added to them
    expect(w.find(".who").text()).toContain(`${num(11)} حديث`);
    expect(w.find(byId("narrator-tab-books")).text()).toContain(num(11));
    const tab = w.find(byId("narrator-tab-mentions"));
    expect(tab.text()).toContain("ذُكر في المتن");
    expect(tab.text()).toContain(num(23));
    await w.find(byId("narrator-tab-books")).trigger("click");
    expect(w.find(byId("narrator-books-what")).text()).toContain("الأسانيد التي ذُكر فيها");
    expect(w.find(byId("narrator-mentions")).exists()).toBe(false);
    await tab.trigger("click");
    await flushPromises();
    expect(w.find(byId("narrator-mentions-what")).text()).toContain("ذُكر ابن أدهم في متونها وليس في أسانيدها");
    expect(w.find(byId("narrator-books")).exists()).toBe(false);
    // a page of twenty texts, each a link to its hadith with its book, the others behind the pager
    const items = () => w.findAll(`${byId("narrator-mentions")} ${byId("nodes-item")}`);
    expect(items()).toHaveLength(20);
    expect(items()[0].attributes("href")).toBe("#/node/200");
    expect(items()[0].text()).toContain("سنن البيهقي الكبرى");
    // the words round his name, marked, and not the beginning of the hadith
    expect(items()[0].findAll("mark").map((m) => m.text())).toEqual(["وابن", "أدهم"]);
    expect(items()[0].find(".snippet").text()).toMatch(/^… .*زرنا يحيى أنا وابن أدهم/);
    expect(items()[0].text()).not.toContain("بداية المتن");
    await w.find(`${byId("narrator-mentions")} ${byId("pager-next")}`).trigger("click");
    await flushPromises();
    expect(items()).toHaveLength(3);
    // a narrator mentioned nowhere has no such tab, though a hadith names him in a second chain
    mentioned = [];
    window.location.hash = "#/narrator/2";
    await flushPromises();
    expect(w.find(byId("narrator-tab-mentions")).exists()).toBe(false);
  });

  it("opens a teacher's or a student's count on the hadiths of the pair, each a link to the reader, the books named", async () => {
    const text = (id: number) => ({ id, book_id: 8, book_title: "مسند أحمد", tarf: null, number: String(id), content: "حدثنا " + id });
    view.mockImplementation((name: string) =>
      Promise.resolve(
        name === "RawiShyoukhSP" ? { total: 1, rows: [[2, "عمر", "", "", "", "", 2, "عمر"]] }
        : name === "RawiTalamizSP" ? { total: 1, rows: [[3, "عثمان", "", "", "", "", 1, "عثمان"]] }
        : { total: 0, rows: [] },
      ),
    );
    call.mockImplementation((path: string, params: { ids?: string; id?: number; teacher?: number }) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "أبو بكر")
        : path === HADITHS_FROM ? (params.teacher === 2 ? [40, 41] : [50])
        : path === TEXTS ? String(params.ids).split(",").map(Number).map(text)
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    // nothing of the pair is asked before the count is opened
    expect(call.mock.calls.some(([p]) => p === HADITHS_FROM || p === TEXTS)).toBe(false);
    const count = w.find(byId("narrator-person-count"));
    expect(count.text()).toBe(ar("2"));
    await count.trigger("click");
    await flushPromises();
    expect(count.attributes("aria-expanded")).toBe("true");
    // his hadiths from his teacher: he is the student
    expect(call).toHaveBeenCalledWith(HADITHS_FROM, { id: 1, teacher: 2 });
    const items = w.findAll(`${byId("narrator-person-hadiths")} ${byId("nodes-item")}`);
    expect(items.map((i) => i.attributes("href"))).toEqual(["#/node/40", "#/node/41"]);
    // of several books: each hadith with its book
    expect(items[0].text()).toContain("مسند أحمد");
    await count.trigger("click");
    expect(w.find(byId("narrator-person-hadiths")).exists()).toBe(false);
    // a student's hadiths from him: the student is the one who narrates
    await w.find(byId("narrator-tab-students")).trigger("click");
    expect(w.find(byId("narrator-person-hadiths")).exists()).toBe(false);
    await w.find(byId("narrator-person-count")).trigger("click");
    await flushPromises();
    expect(call).toHaveBeenCalledWith(HADITHS_FROM, { id: 3, teacher: 1 });
    expect(w.findAll(`${byId("narrator-person-hadiths")} ${byId("nodes-item")}`).map((i) => i.attributes("href"))).toEqual(["#/node/50"]);
    // back to the teachers: his teacher's row closed as it was left, the ids not asked again when opened again
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    expect(w.find(byId("narrator-person-hadiths")).exists()).toBe(false);
    await w.find(byId("narrator-person-count")).trigger("click");
    await flushPromises();
    expect(call.mock.calls.filter(([p, q]) => p === HADITHS_FROM && (q as { teacher: number }).teacher === 2)).toHaveLength(1);
  });

  it("narrows a pair's hadiths to a form of transmission, the most hadiths first", async () => {
    const text = (id: number) => ({ id, book_id: 8, book_title: "مسند أحمد", tarf: null, number: String(id), content: "حدثنا " + id });
    // 12 forms: «عن» in 40 and 41, «حدثنا» in 41 (a hadith of two chains), a chain of no form in 42, 9 more of one
    const more = Array.from({ length: 9 }, (_, i) => ({ form_id: 600 + i, name: `صيغة ${i}`, hadith_ids: [50 + i] }));
    const forms = [
      { form_id: 511, name: "عن", hadith_ids: [40, 41] }, { form_id: 323, name: "حدثنا", hadith_ids: [41] },
      { form_id: null, name: null, hadith_ids: [42] }, ...more,
    ];
    view.mockImplementation((name: string) =>
      Promise.resolve(name === "RawiShyoukhSP" ? { total: 1, rows: [[2, "عمر", "", "", "", "", 12, "عمر"]] } : { total: 0, rows: [] }));
    call.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === NARRATOR ? narrator(1, "أبو بكر")
        : path === HADITHS_FROM ? [40, 41, 42, ...more.map((f) => f.hadith_ids[0])]
        : path === FORMS_FROM ? forms
        : path === TEXTS ? String(params.ids).split(",").map(Number).map(text)
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    await w.find(byId("narrator-person-count")).trigger("click");
    await flushPromises();
    expect(call).toHaveBeenCalledWith(FORMS_FROM, { id: 1, teacher: 2 });
    const chips = () => w.findAll(byId("narrator-pair-form"));
    const label = (c: ReturnType<typeof chips>[number]) => c.text().replace(/\s+/g, " ");
    // all of them first, then the forms the most hadiths first, the first 8; a chain of no form named so
    expect(chips().map(label).slice(0, 4)).toEqual([`كل الصيغ ${num(12)}`, `عن ${num(2)}`, `حدثنا ${num(1)}`, `بلا صيغة ${num(1)}`]);
    expect(chips()).toHaveLength(9);
    expect(w.find(byId("narrator-pair-forms-more")).text()).toBe(`+${num(4)}`);
    const shown = () => w.findAll(`${byId("narrator-person-hadiths")} ${byId("nodes-item")}`).map((i) => i.attributes("href"));
    expect(shown()).toHaveLength(12);
    // a form narrows the list to its hadiths
    await chips()[2].trigger("click");
    await flushPromises();
    expect(chips()[2].attributes("aria-pressed")).toBe("true");
    expect(shown()).toEqual(["#/node/41"]);
    await chips()[1].trigger("click");
    await flushPromises();
    expect(shown()).toEqual(["#/node/40", "#/node/41"]);
    // the bar opened whole; all of them again
    await w.find(byId("narrator-pair-forms-more")).trigger("click");
    expect(chips()).toHaveLength(13);
    expect(w.find(byId("narrator-pair-forms-more")).exists()).toBe(false);
    await chips()[0].trigger("click");
    await flushPromises();
    expect(shown()).toHaveLength(12);
  });

  it("lists the teachers most hadiths first, or by name, and says what the numbers are", async () => {
    view.mockImplementation((name: string) =>
      Promise.resolve(
        name === "RawiShyoukhSP"
          ? { total: 3, rows: [[2, "علي", "", "", "", "", 1, "علي"], [3, "عمر", "", "", "", "", 7, "عمر"], [4, "عثمان", "", "", "", "", 1, "عثمان"]] }
          : { total: 0, rows: [] },
      ),
    );
    call.mockImplementation((path: string) => Promise.resolve(path === NARRATOR ? narrator(1, "أبو بكر") : []));
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    const names = () => w.findAll(`${byId("narrator-teachers")} .pname a`).map((a) => a.text());
    // the most hadiths first by default, a tie by name
    expect(names()).toEqual(["عمر", "عثمان", "علي"]);
    expect(w.find(byId("narrator-people-what")).text()).toContain("الرواة الذين روى عنهم أبو بكر");
    await w.find(byId("narrator-people-sort-name")).trigger("click");
    expect(names()).toEqual(["عثمان", "علي", "عمر"]);
    // the students say whose hadiths the numbers are
    await w.find(byId("narrator-tab-students")).trigger("click");
    expect(w.find(byId("narrator-people-what")).text()).toContain("الرواة الذين رووا عن أبو بكر");
  });

  it("draws a long list of teachers a page at a time, the filter finding in all of it", async () => {
    // 650 teachers, the most hadiths first: teacher 1000 + i has 650 - i hadiths
    const rows = Array.from({ length: 650 }, (_, i) => [1000 + i, `شيخ ${i}`, "", "", "", "", 650 - i, `شيخ ${i}`]);
    view.mockImplementation((name: string) =>
      Promise.resolve(name === "RawiShyoukhSP" ? { total: rows.length, rows } : { total: 0, rows: [] }));
    call.mockImplementation((path: string) => Promise.resolve(path === NARRATOR ? narrator(1, "أبو بكر") : []));
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    const drawn = () => w.findAll(`${byId("narrator-teachers")} ${byId("narrator-person")}`);
    expect(drawn()).toHaveLength(50);
    // the tab counts them all, the pager says where the page is
    expect(w.find(byId("narrator-tab-teachers")).text()).toContain(num(650));
    const pager = () => w.find(byId("narrator-people-pager"));
    const status = () => pager().find(byId("pager-status")).text();
    expect(status()).toBe(`الصفحة ${ar(1)} من ${ar(13)} | ${num(1)}–${num(50)} من ${num(650)}`);
    await pager().find(byId("pager-next")).trigger("click");
    expect(drawn()).toHaveLength(50);
    expect(drawn()[0]?.attributes("data-id")).toBe("1050");
    await pager().find("[data-page='13']").trigger("click");
    expect(drawn().map((r) => r.attributes("data-id"))).toEqual(Array.from({ length: 50 }, (_, i) => String(1600 + i)));
    expect(pager().find(byId("pager-next")).attributes("disabled")).toBeDefined();
    // the filter finds a teacher past the first page; emptied, the list starts again from its first page
    await w.find(".people-bar input").setValue("شيخ 640");
    expect(drawn().map((r) => r.attributes("data-id"))).toEqual(["1640"]);
    expect(pager().exists()).toBe(false);
    await w.find(".people-bar input").setValue("");
    expect(drawn()[0]?.attributes("data-id")).toBe("1000");
    expect(status()).toContain(`الصفحة ${ar(1)} من`);
    // another order starts again from the first page too
    await pager().find(byId("pager-next")).trigger("click");
    await w.find(byId("narrator-people-sort")).findAll("button")[1]?.trigger("click");
    expect(status()).toContain(`الصفحة ${ar(1)} من`);
  });

  it("reads the sayings on him a page at a time", async () => {
    const texts = Array.from({ length: 60 }, (_, i) => ({ say_ids: [i + 1], text: `قول ${i + 1}` }));
    const says = [group(["يحيى"], texts)];
    call.mockImplementation((path: string) =>
      Promise.resolve(path === NARRATOR ? narrator(1, "أبو بكر") : path === SAYINGS ? says : []));
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    await w.find(byId("narrator-tab-sayings")).trigger("click");
    expect(w.findAll(byId("narrator-saying"))).toHaveLength(50);
    await w.find(byId("narrator-sayings-pager")).find(byId("pager-next")).trigger("click");
    expect(w.findAll(byId("narrator-saying")).map((s) => s.find("p").text())).toEqual(texts.slice(50).map((s) => s.text));
    // the critic's name again over the page that goes on with him
    expect(w.findAll(byId("narrator-critic-name")).map((c) => c.text())).toEqual(["يحيى"]);
  });

  it("reads the names a page at a time, every match reachable, and a narrator reached from a link on his page", async () => {
    const rows = Array.from({ length: 120 }, (_, i) => [i + 1, `راو ${String(i + 1).padStart(3, "0")}`]);
    everyone.mockResolvedValue(rows.map(([id, name]) => listed(Number(id), String(name))));
    call.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      Promise.resolve(path === NARRATOR ? narrator(Number(id), `راو ${String(id).padStart(3, "0")}`) : []));
    // the names are read once a module: a fresh one reads these
    vi.resetModules();
    const w = await mountScreen((await import("./NarratorsScreen.vue")).default);
    const names = () => w.findAll(byId("narrators-row")).map((a) => a.text());
    expect(names()).toHaveLength(50);
    const pager = () => w.find(byId("narrators-pager"));
    await pager().find("[data-page='3']").trigger("click");
    expect(names()).toEqual(rows.slice(100).map((r) => r[1]));
    await w.find(byId("narrators-filter")).setValue("راو 07");
    // what was typed as it was typed first (راو 070…079), then the names holding its words apart (راو 007, راو 107)
    const typed = rows.filter((r) => String(r[1]).includes("راو 07")).map((r) => r[1]);
    const apart = rows.filter((r) => String(r[1]).includes("07") && !String(r[1]).includes("راو 07")).map((r) => r[1]);
    expect(apart).toEqual(["راو 007", "راو 107"]);
    expect(names()).toEqual([...typed, ...apart]);
    expect(pager().exists()).toBe(false);
    await w.find(byId("narrators-filter")).setValue("");
    expect(names()[0]).toBe("راو 001");
    window.location.hash = "#/narrator/77";
    await flushPromises();
    expect(pager().find(byId("pager-current")).text()).toBe("2");
    expect(w.find(".names a.on").text()).toBe("راو 077");
  });

  it("keeps the names found when a narrator is opened from them, and when it goes back to them", async () => {
    // 120 names: «راو 07» finds 12, «راو 077» marked among them once opened
    const rows = Array.from({ length: 120 }, (_, i) => [i + 1, `راو ${String(i + 1).padStart(3, "0")}`]);
    everyone.mockResolvedValue(rows.map(([id, name]) => listed(Number(id), String(name))));
    call.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      Promise.resolve(path === NARRATOR ? narrator(Number(id), `راو ${String(id).padStart(3, "0")}`) : []));
    vi.resetModules();
    const { back } = await import("../router");
    const w = await mountScreen((await import("./NarratorsScreen.vue")).default);
    const names = () => w.findAll(byId("narrators-row")).map((a) => a.text());
    const box = () => (w.find(byId("narrators-filter")).element as HTMLInputElement).value;
    await w.find(byId("narrators-filter")).setValue("راو 07");
    const found = names();
    expect(found).toHaveLength(12);
    const row = w.findAll(byId("narrators-row")).find((a) => a.text() === "راو 077");
    await row?.trigger("click");
    await flushPromises();
    // his card beside the names found, his name marked among them
    expect(window.location.hash).toBe("#/narrator/77");
    expect(w.find(byId("narrator-panel")).exists()).toBe(true);
    expect(box()).toBe("راو 07");
    expect(names()).toEqual(found);
    expect(w.find(".names a.on").text()).toBe("راو 077");
    // another one from the same names, then back twice: the names found all the way
    await w.findAll(byId("narrators-row")).find((a) => a.text() === "راو 071")?.trigger("click");
    await flushPromises();
    expect(names()).toEqual(found);
    back();
    await flushPromises();
    expect(w.find(".names a.on").text()).toBe("راو 077");
    back();
    await flushPromises();
    expect(box()).toBe("راو 07");
    expect(names()).toEqual(found);
    // a filter changed on a narrator's step is the one carried on from there, and the step before keeps its own
    await w.findAll(byId("narrators-row")).find((a) => a.text() === "راو 077")?.trigger("click");
    await flushPromises();
    await w.find(byId("narrators-filter")).setValue("راو 1");
    back();
    await flushPromises();
    expect(box()).toBe("راو 07");
  });

  it("goes back to where the list starts when the filter is emptied, his card still beside it", async () => {
    const rows = Array.from({ length: 120 }, (_, i) => [i + 1, `راو ${String(i + 1).padStart(3, "0")}`]);
    everyone.mockResolvedValue(rows.map(([id, name]) => listed(Number(id), String(name))));
    call.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      Promise.resolve(path === NARRATOR ? narrator(Number(id), `راو ${String(id).padStart(3, "0")}`) : []));
    vi.resetModules();
    const w = await mountScreen((await import("./NarratorsScreen.vue")).default);
    const names = () => w.findAll(byId("narrators-row")).map((a) => a.text());
    await w.find(byId("narrators-filter")).setValue("راو 07");
    await w.findAll(byId("narrators-row")).find((a) => a.text() === "راو 077")?.trigger("click");
    await flushPromises();
    const list = w.find(byId("narrators-table")).element as HTMLElement;
    list.scrollTop = 200;
    await w.find(byId("narrators-filter")).setValue("");
    await flushPromises();
    // the first page as the screen opened on, nobody kept at its head, from its top
    expect(names()).toEqual(rows.slice(0, 50).map((r) => r[1]));
    expect(w.find(byId("narrators-pager")).find(byId("pager-current")).text()).toBe("1");
    expect(list.scrollTop).toBe(0);
    expect(w.find(byId("narrator-panel")).exists()).toBe(true);
    // another narrator opened is kept in view again
    window.location.hash = "#/narrator/107";
    await flushPromises();
    expect(w.find(".names a.on").text()).toBe("راو 107");
  });
  it("offers the narrators opened last above the list while its filter is empty, each opened again by a click", async () => {
    call.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      Promise.resolve(path === NARRATOR ? { ...narrator(Number(id), id === 2 ? "عمر" : "عثمان"), death_year: id === 2 ? "23" : "35" } : []));
    // fresh modules: the screens of the tests before still follow the address
    vi.resetModules();
    const { forgetNarrators, keepNarrator, recentNarrators } = await import("../recentNarrators");
    const tabs = await import("../tabs");
    forgetNarrators();
    keepNarrator({ id: 3, name: "عثمان", died: "35" });
    window.location.hash = "#/narrator/2";
    const w = await mountScreen((await import("./NarratorsScreen.vue")).default);
    // the one shown is kept first, with his year of death, and not offered while he is shown
    expect(recentNarrators.items).toEqual([{ id: 2, name: "عمر", died: "23" }, { id: 3, name: "عثمان", died: "35" }]);
    const offered = () => w.findAll(byId("narrators-recent-item")).map((a) => a.text());
    expect(offered()).toEqual(["عثمان"]);
    await w.find(byId("narrators-recent-item")).trigger("click");
    await flushPromises();
    expect(tabs.pathOf(tabs.activeTab())).toBe("/narrator/3");
    expect(w.find(byId("narrator-name")).text()).toBe("عثمان");
    expect(offered()).toEqual(["عمر"]);
    // a filter typed hides them: the names found are what is looked at
    await w.find(byId("narrators-filter")).setValue("عم");
    expect(w.find(byId("narrators-recent")).exists()).toBe(false);
    await w.find(byId("narrators-filter")).setValue("");
    expect(w.find(byId("narrators-recent")).exists()).toBe(true);
    forgetNarrators();
  });
  it("draws the digits of Ibn Hajar's and al-Dhahabi's words as the books' own (the Taqrib's «[8102]», his dates)", async () => {
    view.mockImplementation((name: string) =>
      Promise.resolve(name === "RawiShyoukhSP" ? { total: 1, rows: [[2, "عمر", "", "", "", "الثالثة [5]", 5, "عمر"]] } : { total: 0, rows: [] }));
    call.mockImplementation((path: string) =>
      Promise.resolve(
        path === NARRATOR ? { ...narrator(1, "حرملة"), rank_ibn_hajar: "مقبول [8102]", rank_dhahabi: "ولد 120 ، ومات 198", tabaqa: "الرابعة [8102]" }
        : path === GRADES ? [{ id: 2, grade: null, rank_ibn_hajar: "مقبول [8102]" }]
        : [],
      ),
    );
    window.location.hash = "#/narrator/1";
    const w = await mountScreen(NarratorsScreen);
    expect(w.find(byId("narrator-rank-ibn-hajar")).attributes("data-digits")).toBe("book");
    expect(w.find(byId("narrator-rank-dhahabi")).attributes("data-digits")).toBe("book");
    // his generation's words too, which hold the Taqrib's numbers as well
    expect(w.find(byId("narrator-tabaqa")).attributes("data-digits")).toBe("book");
    await w.find(byId("narrator-tab-teachers")).trigger("click");
    expect(w.find(`${byId("narrator-teachers")} ${byId("narrator-person-tabaqa")}`).attributes("data-digits")).toBe("book");
    const words = w.find(`${byId("narrator-teachers")} ${byId("narrator-person-words")}`);
    expect(words.attributes("data-digits")).toBe("book");
    // the tooltip is not drawn text: it takes the app's digits where it is set
    expect(words.attributes("title")).toBe(`مقبول [${ar("8102")}]`);
  });
});
