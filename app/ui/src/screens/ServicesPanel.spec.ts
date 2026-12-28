import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { forgetNames } from "../names";
import { byId } from "../test-helpers";
import { forgetIndexKinds } from "../vocabulary";
import { forgetRefCards, refCard } from "../refCard";
import { forgetSubjects } from "../subjects";
import { forgetTakhreej } from "../takhreej";
import { activePath, resetTabs, tabs } from "../tabs";
import ServicesPanel from "./ServicesPanel.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const kinds = (...codes: string[]) => codes.map((code, bit) => ({ bit, code, name: code }));
/** The takhreej of hadith 5, its narrations by their ids. */
const narrations = (...ids: number[]) => ids.map((id) => ({ id, same_words: true }));
const ref = (node_id: number, book_title: string, part: number, page: number, hadith_number: string | null, link: number) =>
  ({ node_id, book_id: 1, book_title, part, page, hadith_number, link_ids: [link] });
/** A scholar's judgments on a hadith as /v1/hadith/{id}/judgments/by-scholar gives them: (id, text, reference). */
const judgedBy = (scholar_id: number, scholar_name: string, judgments: [number, string, ReturnType<typeof ref>?][]) => ({
  scholar_id,
  scholar_name,
  judgments: judgments.map(([id, text, r]) => ({ judgment_ids: [id], text, refs: r === undefined ? [] : [r] })),
});

describe("ServicesPanel", () => {
  beforeEach(() => {
    get.mockReset();
    forgetNames();
    forgetTakhreej();
    forgetIndexKinds();
  });

  const show = (hadith: number, content: string | null = null) =>
    mount(ServicesPanel, { props: { hadith, content } });

  it("opens the names of people in the index of notable people, not as narrators", async () => {
    const kind = (id: number, title: string, parent_id: number, tag: string) => ({ id, title, parent_id, tag });
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("proper_names")
        : path === "/v1/index-kinds" ? [kind(1, "فهارس", 0, ""), kind(3, "أعلام", 1, ""), kind(4, "رجل", 3, "علم_رجل"), kind(14, "شعر", 1, "شعر")]
        : [],
      ),
    );
    const w = show(5, '<مسألة>قال <علم_رجل ربط="21692">البخاري</علم_رجل> و<شعر ربط="3">بيت</شعر></مسألة>');
    await flushPromises();
    const links = w.findAll(byId("services-link"));
    expect(links).toHaveLength(1);
    expect(links[0]?.text()).toBe("البخاري");
    expect(links[0]?.attributes("href")).toBe("#/reference/indexes/4/21692");
  });

  it("opens each topic of the hadith, and each over it, in the tree of the topics", async () => {
    forgetSubjects();
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("subjects")
        : path === "/v1/nodes/{id}/subjects" ? [{ id: 70, title: "العقيدة ‹ الإيمان" }, { id: 9, title: "ليس في الشجرة" }]
        : path === "/v1/subjects" ? [{ id: 68, title: "العقيدة", parent_id: 0 }, { id: 70, title: "الإيمان", parent_id: 68 }]
        : [],
      ),
    );
    resetTabs("/node/5");
    const w = show(5);
    await flushPromises();
    expect(w.findAll(byId("services-item")).map((i) => i.text())).toEqual(["العقيدة › الإيمان", "ليس في الشجرة"]);
    const topics = w.findAll(byId("services-topic"));
    expect(topics.map((t) => t.attributes("href"))).toEqual(["#/subjects/68", "#/subjects/70", "#/subjects/9"]);
    await topics[1]?.trigger("click");
    expect(activePath()).toBe("/subjects/70");
    expect(tabs.list).toHaveLength(2);
  });

  it("names the narrators of the chains in one call", async () => {
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("isnad")
        : path === "/v1/hadith/{id}/isnads" ? [{ id: 1, narrators: [3, 2, 1] }, { id: 2, narrators: [4, 2, 1] }]
        : path === "/v1/narrators/names" ? ["أ", "ب", "ج", "د"].map((name, i) => ({ id: i + 1, name }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(w.findAll(byId("services-item"))).toHaveLength(2);
    expect(get.mock.calls.filter(([p]) => p === "/v1/narrators/names")).toHaveLength(1);
    expect(get.mock.calls.some(([p]) => p === "/v1/narrators/{id}")).toBe(false);
  });

  it("shows the services of the hadith given last, whatever order the answers come in", async () => {
    const held = new Map<number, () => void>();
    get.mockImplementation((path: string, { id }: { id?: number } = {}) =>
      path === "/v1/hadith/{id}/services"
        ? Promise.resolve(kinds("grade"))
        : path === "/v1/hadith/{id}/judgments/by-scholar"
          ? new Promise((r) => held.set(Number(id), () => r([judgedBy(1, "ع", [[id ?? 0, "حكم " + String(id)]])])))
          : Promise.resolve([]),
    );
    const w = show(5);
    await flushPromises();
    await w.setProps({ hadith: 6 });
    await flushPromises();
    held.get(6)?.();
    await flushPromises();
    held.get(5)?.();
    await flushPromises();
    expect(w.find(byId("judgment-saying")).text()).toContain("حكم 6");
  });

  it("shows each judgment under its scholar, with its reference opening the passage", async () => {
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("grade")
        : path === "/v1/hadith/{id}/judgments/by-scholar"
          ? [
              judgedBy(12982, "الدارقطني", [[480389, "والصحيح حديث المغيرة", ref(755060, "العلل الواردة في الأحاديث النبوية", 7, 111, null, 75012442)]]),
              judgedBy(10859, "الترمذي", [[187, "حسن غريب", ref(101706, "جامع الترمذي", 5, 247, "3185", 4034882)]]),
            ]
          : [],
      ),
    );
    const w = show(89054);
    await flushPromises();
    expect(w.findAll(byId("judgment-critic-name")).map((n) => n.text())).toEqual(["الدارقطني", "الترمذي"]);
    expect(w.findAll(byId("judgment-saying"))[0]?.text()).toContain("والصحيح حديث المغيرة");
    const refs = w.findAll(byId("judgment-saying-ref"));
    expect(refs.map((r) => r.attributes("href"))).toEqual(["#/node/755060/75012442", "#/node/101706/4034882"]);
    expect(refs[0]?.text()).toBe("العلل الواردة في الأحاديث النبوية 7/111");
    expect(refs[1]?.text()).toBe("جامع الترمذي 5/247 برقم 3185");
    expect(w.find(byId("services-empty")).exists()).toBe(false);
    // one call for the whole section, and one for the records of its scholars
    expect(get.mock.calls.map(([p]) => p).slice(1)).toEqual(["/v1/hadith/{id}/judgments/by-scholar", "/v1/narrators/grades"]);
  });

  it("cites each service text by its book, part and page, its passage marked, as a reference", async () => {
    // Sahih al-Bukhari 3's «السيرة»: Ibn Hisham 1/234 (node 814221), the passage its matn (81002621)
    const sira = '<مسألة>قال ابن إسحاق: <متن ربط="81002621" نوع="مرفوع">أول ما بدئ به</متن> وغيره.</مسألة>';
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("biography")
        : path === "/v1/hadith/{id}/service-texts"
          ? [
              { id: 814221, book_id: 81, book_title: "السيرة النبوية", content: sira, part: 1, page: 234, links: [81002621], roles: [] },
              { id: 9, book_id: 6, book_title: "فتح الباري", content: "شرح", part: 1, page: 3, links: [], roles: [] },
            ]
          : [],
      ),
    );
    const w = show(7);
    await flushPromises();
    const refs = w.findAll(byId("services-text-ref"));
    expect(refs.map((r) => r.text())).toEqual(["السيرة النبوية 1/234", "فتح الباري 1/3"]);
    expect(refs.map((r) => r.attributes("href"))).toEqual(["#/node/814221/81002621", "#/node/9"]);
    expect(refs[0]?.classes()).toContain("reflink");
    // the passage the data names is marked in the text shown too
    expect(w.findAll(byId("viewer-passage")).map((m) => m.text())).toEqual(["أول ما بدئ به"]);
  });

  it("says of each text of «الربط بالمخالف» whether the hadith is الأصل or المخالف there, and labels the roles in it", async () => {
    // Sahih al-Bukhari 7 (node 11): the مخالف in شرح مشكل الآثار 1/444 (node 297560), the أصل in 5/229 (node 298046)
    const kisra =
      '<مسألة>( <أصل><متن ربط="85000775" نوع="مرفوع">إذا هلك كسرى</متن></أصل>) . ( <مخالف><متن ربط="85000771" نوع="مرفوع">أن رسول الله كتب إلى قيصر</متن></مخالف>) .</مسألة>';
    const heraclius = '<مسألة>( <أصل><متن ربط="85003201" نوع="مرفوع">أن هرقل دعا</متن></أصل>) .</مسألة>';
    get.mockImplementation((path: string, params: { types?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("mukhtalaf")
        : path === "/v1/hadith/{id}/service-texts" && params.types === "11,12,13,14"
          ? [
              { id: 297560, book_id: 85, book_title: "شرح مشكل الآثار", content: kisra, part: 1, page: 444, links: [85000771], roles: [{ link: 85000771, role: "مخالف" }] },
              { id: 298046, book_id: 85, book_title: "شرح مشكل الآثار", content: heraclius, part: 5, page: 229, links: [85003201], roles: [{ link: 85003201, role: "أصل" }] },
            ]
          : [],
      ),
    );
    const w = show(11);
    await flushPromises();
    const roles = w.findAll(byId("services-text-role"));
    expect(roles.map((r) => [r.text(), r.attributes("data-role"), r.classes("main")])).toEqual([
      ["المخالف", "مخالف", false],
      ["الأصل", "أصل", true],
    ]);
    // each text's role after its reference, in its own article
    const texts = w.findAll(byId("services-text"));
    expect(texts.map((t) => t.find(byId("services-text-role")).text())).toEqual(["المخالف", "الأصل"]);
    // in the text, each quoted hadith named by its role, the hadith's own passage marked
    expect(texts[0]?.findAll(byId("text-role")).map((r) => r.text())).toEqual(["الأصل", "المخالف"]);
    expect(texts[0]?.findAll(byId("viewer-passage")).map((m) => m.text())).toEqual(["أن رسول الله كتب إلى قيصر"]);
  });

  it("reads a hadith of its lists whole in the large card when the pointer or the keyboard rests on it, not a topic or an index item", async () => {
    forgetRefCards();
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("takhreej")
        : path === "/v1/hadith/{id}/takhreej" ? narrations(5, 102)
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 2, book_title: "صحيح مسلم", tarf: "ط", number: "1907" }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    await w.find(byId("services-link")).trigger("focus");
    expect(refCard.place).toMatchObject({ node: 102, book: "صحيح مسلم", number: "1907", large: true });
    await w.find(byId("services-link")).trigger("click");
    expect(refCard.place).toBeNull();
  });

  it("gives beside each hadith of the takhreej the book and the chapter it is in", async () => {
    // three of Sahih al-Bukhari 1's: a chapter in a book, a book without chapters, and a text under no heading
    const over = [
      { id: 73, section: "كتاب الإيمان", chapter: "باب ما جاء أن الأعمال بالنية" },
      { id: 74, section: "في النية في الأعمال", chapter: null },
      { id: 75, section: null, chapter: null },
    ];
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("takhreej")
        : path === "/v1/hadith/{id}/takhreej" ? narrations(5, 73, 74, 75)
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, book_title: "صحيح البخاري", tarf: "ط", number: id }))
        : path === "/v1/nodes/chapters" ? over
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(get).toHaveBeenCalledWith("/v1/nodes/chapters", { ids: "73,74,75" });
    const beside = w.findAll(byId("services-link")).map((a) => (a.find(byId("services-chapter")).exists() ? a.find(byId("services-chapter")).text() : null));
    expect(beside).toEqual(["كتاب الإيمان، باب ما جاء أن الأعمال بالنية", "في النية في الأعمال", null]);
  });

  it("sets the places of the takhreej worded otherwise after the others, under a heading of their count on each page", async () => {
    const ids = Array.from({ length: 60 }, (_, i) => 100 + i);
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("takhreej")
        // 101 and what follows 102 have other words
        : path === "/v1/hadith/{id}/takhreej" ? [{ id: 5, same_words: true }, ...ids.map((id) => ({ id, same_words: id === 100 || id === 102 }))]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 2, book_title: "صحيح مسلم", tarf: id, number: id }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    const heading = () => w.findAll(byId("services-takhreej-otherwise")).map((h) => h.text());
    const listed = () => w.findAll(byId("services-link")).map((a) => a.attributes("href"));
    expect(listed().slice(0, 4)).toEqual(["#/node/100", "#/node/102", "#/node/101", "#/node/103"]);
    expect(heading()).toEqual(["58 موضعًا بلفظ مختلف قليلًا أو كثيرًا، أو لم يُذكر:"]);
    expect(w.findAll(".links li")[2]?.find(byId("services-takhreej-otherwise")).exists()).toBe(true);
    await w.find(byId("pager-next")).trigger("click");
    await flushPromises();
    expect(heading()).toHaveLength(1);
    expect(w.findAll(".links li")[0]?.find(byId("services-takhreej-otherwise")).exists()).toBe(true);
  });

  it("gives each hadith of the takhreej and of the compared texts its part, page and number, and of these only what there is", async () => {
    const cards: Record<number, object> = {
      63872: { book_title: "سنن النسائي", number: "75 / 1 ", part: 1, page: 39 },
      92208: { book_title: "سنن أبي داود", number: null, part: 2, page: 281 },
      102: { book_title: "صحيح البخاري", number: "54 ", part: null, page: null },
    };
    const answer = (code: string) => (path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds(code)
        : path === "/v1/hadith/{id}/takhreej" ? narrations(5, 63872, 92208, 102)
        : path === "/v1/matn-comparisons/{master}" ? [{ slave: 63872, note: "بنحوه.", sort: 30 }]
        : path === "/v1/nodes/chapters" ? [{ id: 63872, section: "كتاب الطهارة", chapter: "باب النية في الوضوء" }]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, tarf: "ط", ...cards[Number(id)] }))
        : [],
      );
    get.mockImplementation(answer("takhreej"));
    const w = show(5);
    await flushPromises();
    expect(w.findAll(byId("services-place")).map((p) => p.text())).toEqual(["برقم 54", "1/39 برقم 75 / 1", "2/281"]);
    // the compared texts have them too, with the chapter
    get.mockImplementation(answer("matn_comparison"));
    await w.setProps({ hadith: 6 });
    await flushPromises();
    expect(w.findAll(byId("services-place")).map((p) => p.text())).toEqual(["1/39 برقم 75 / 1"]);
    expect(w.findAll(byId("services-chapter")).map((c) => c.text())).toEqual(["كتاب الطهارة، باب النية في الوضوء"]);
  });

  it("lists after the hadith of the takhreej where the takhreej and ilal books speak of it, each a reference", async () => {
    // Sahih al-Bukhari 1: العلل الواردة 2/191 (its passage 75002152), تحفة الأشراف 8/90 and 8/92 (no passage)
    const book = (node_id: number, book_id: number, book_title: string, part: number, page: number, link_ids: number[]) =>
      ({ node_id, book_id, book_title, part, page, hadith_number: null, link_ids });
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("takhreej")
        : path === "/v1/hadith/{id}/takhreej" ? narrations(5, 102)
        : path === "/v1/hadith/{id}/takhreej-books"
          ? [
              book(753980, 75, "العلل الواردة في الأحاديث النبوية", 2, 191, [75002152]),
              book(921675, 93, "تحفة الأشراف بمعرفة الأطراف", 8, 90, []),
              book(921677, 93, "تحفة الأشراف بمعرفة الأطراف", 8, 92, []),
            ]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 2, book_title: "صحيح مسلم", tarf: "ط", number: "1907" }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    // the hadith in the other books first, the hadith itself left out
    expect(w.findAll(byId("services-link")).map((a) => a.attributes("href"))).toEqual(["#/node/102"]);
    expect(w.find(byId("services-takhreej-books")).text()).toBe("في كتب التخريج والعلل");
    // a book once, with the part and page of each of its passages
    const lines = w.findAll(byId("takhreej-book"));
    expect(lines.map((l) => l.find(".title").text())).toEqual(["العلل الواردة في الأحاديث النبوية", "تحفة الأشراف بمعرفة الأطراف"]);
    const refs = w.findAll(byId("takhreej-book-ref"));
    expect(refs.map((r) => r.text())).toEqual(["2/191", "8/90", "8/92"]);
    expect(refs.map((r) => r.attributes("href"))).toEqual(["#/node/753980/75002152", "#/node/921675", "#/node/921677"]);
    expect(refs[0]?.classes()).toContain("reflink");
    expect(w.find(byId("services-empty")).exists()).toBe(false);
  });

  it("shows the takhreej books of a hadith whose takhreej has no other hadith", async () => {
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("takhreej")
        : path === "/v1/hadith/{id}/takhreej-books"
          ? [{ node_id: 753980, book_id: 75, book_title: "العلل", part: 2, page: 191, hadith_number: null, link_ids: [] }]
          : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(w.find(byId("services-empty")).exists()).toBe(false);
    expect(w.findAll(byId("takhreej-book-ref"))).toHaveLength(1);
  });

  it("numbers the additions of a merged text, each number opening its sources, with all of them under the text", async () => {
    // the head of Sahih al-Bukhari 1's (18888)
    const doc = (id: number, n: string, part: number, page: number): string =>
      `<Document MainID="${id}" HadithNum="${n} " HadithNum2=" " HadithNumH="9 " PartNum="${part}" PageNum="${page}"/>`;
    const text = '<Root ID="18888">قَالَ :  <MMHit HIDs="10720 179926 " MMID="0" MMSText="يا أيها الناس"> يَا أَيُّهَا النَّاسُ </MMHit>إِنَّمَا  <MMHit HIDs="23238 " MMID="1" MMSText="إن"> وفي رواية : إِنَّ </MMHit>الْأَعْمَالُ'
      + `<MMMainHadith><MutonBook BookName="شرح مشكل الآثار">${doc(295963, "5106", 13, 106)}</MutonBook></MMMainHadith>`
      + `<MMPortionsFootNote><MMPortionSources ID="0"><Muton><MutonBook BookName="صحيح البخاري">${doc(10720, "6953", 9, 22)}</MutonBook>`
      + `<MutonBook BookName="مسند الطيالسي">${doc(179926, "37", 1, 41)}</MutonBook></Muton></MMPortionSources>`
      + `<MMPortionSources ID="1"><Muton><MutonBook BookName="المنتقى">${doc(23238, "", 1, 31)}</MutonBook></Muton></MMPortionSources></MMPortionsFootNote></Root>`;
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("compound_matn")
        : path === "/v1/hadith/{id}/compound-matns" ? [18888]
        : path === "/v1/compound-matns/{id}" ? { text }
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(w.find(byId("compound-text")).text().replace(/\s+/g, " ")).toBe("قَالَ : [يَا أَيُّهَا النَّاسُ (1)] إِنَّمَا [وفي رواية : إِنَّ (2)] الْأَعْمَالُ");
    const cited = (root: ReturnType<typeof w.find>): string[] => root.findAll(byId("compound-book")).map((b) => b.text());
    expect(cited(w.find(byId("compound-base")))).toEqual(["شرح مشكل الآثار 13/106 برقم 5106"]);
    const of = w.findAll(byId("compound-sources-of"));
    expect(of.map((o) => [o.attributes("data-number"), cited(o)])).toEqual([
      ["1", ["صحيح البخاري 9/22 برقم 6953", "مسند الطيالسي 1/41 برقم 37"]],
      ["2", ["المنتقى 1/31"]],
    ]);
    expect(w.findAll(byId("compound-source")).map((a) => a.attributes("href"))).toEqual(
      ["#/node/295963", "#/node/10720", "#/node/179926", "#/node/23238"],
    );
    // the number, beside the reader's words
    expect(cited(w.find(byId("compound-popover")))).toEqual([]);
    await w.find(byId("compound-number-1")).trigger("click");
    await flushPromises();
    expect(cited(w.find(byId("compound-popover")))).toEqual(["صحيح البخاري 9/22 برقم 6953", "مسند الطيالسي 1/41 برقم 37"]);
  });

  it("shows a merged text without additions whole, what the data says of it apart", async () => {
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("compound_matn")
        : path === "/v1/hadith/{id}/compound-matns" ? [11]
        : path === "/v1/compound-matns/{id}" ? { text: "<Root>لَا فَرَعَةَ<CompounMatnSame> متن هذا الحديث في جميع الروايات متطابق </CompounMatnSame></Root>" }
        : [],
      ),
    );
    const w = show(7);
    await flushPromises();
    expect(w.find(byId("compound-text")).text()).toBe("لَا فَرَعَةَ");
    expect(w.find(byId("compound-note")).text()).toBe("متن هذا الحديث في جميع الروايات متطابق");
    expect(w.find(byId("compound-sources")).exists()).toBe(false);
    expect(w.find(byId("services-empty")).exists()).toBe(false);
  });

  it("lists the commentaries by book in the order given, each a closed line that opens its text and closes it", async () => {
    const cards: Record<number, object> = {
      344857: { book_id: 34, book_title: "فتح الباري", part: 1, page: 518, tarf: "بدء الوحي" },
      344955: { book_id: 34, book_title: "فتح الباري", part: 1, page: 163, tarf: "ما جاء إن الأعمال" },
      358852: { book_id: 35, book_title: "المنهاج", part: 13, page: 47, tarf: "حدثنا" },
    };
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("sharh")
        : path === "/v1/hadith/{id}/commentaries" ? [344857, 344955, 358852]
        : path === "/v1/nodes/cards" ? [358852, 344955, 344857].map((id) => ({ id, number: null, ...cards[id] }))
        : path === "/v1/nodes/texts" ? [{ id: Number(params.ids), content: "شرح " + String(params.ids) }]
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    const rows = () => w.findAll(".links > li").map((l) => [
      l.find(byId("services-commentary-book")).exists() ? l.find(byId("services-commentary-book")).text() : "",
      l.find(byId("services-text-ref")).text(),
      l.find(byId("services-commentary")).text(),
      l.find(byId("services-text")).exists() ? l.find(byId("services-text")).text() : null,
    ]);
    expect(rows()).toEqual([
      ["فتح الباري", "1/518", "بدء الوحي", null],
      ["", "1/163", "ما جاء إن الأعمال", null],
      ["المنهاج", "13/47", "حدثنا", null],
    ]);
    expect(w.findAll(byId("services-text-ref")).map((a) => a.attributes("href"))).toEqual(["#/node/344857", "#/node/344955", "#/node/358852"]);
    // no text is read before it is asked for, and it is read once
    const reads = () => get.mock.calls.filter(([p]) => p === "/v1/nodes/texts").length;
    expect(reads()).toBe(0);
    const second = w.findAll(byId("services-commentary"))[1];
    // closed from far down in it, its line is brought back into view; opened, nothing moves
    const brought = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
    await second?.trigger("click");
    await flushPromises();
    expect(brought).not.toHaveBeenCalled();
    expect(rows().map((r) => r[3])).toEqual([null, "شرح 344955", null]);
    expect(second?.attributes("aria-expanded")).toBe("true");
    await second?.trigger("click");
    await flushPromises();
    expect(rows().map((r) => r[3])).toEqual([null, null, null]);
    expect(brought).toHaveBeenCalledTimes(1);
    brought.mockRestore();
    await second?.trigger("click");
    expect(rows()[1]?.[3]).toBe("شرح 344955");
    expect(reads()).toBe(1);
  });

  it("shows an only commentary open, under its reference", async () => {
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("sharh")
        : path === "/v1/hadith/{id}/commentaries" ? [9]
        : path === "/v1/nodes/texts" ? [{ id: 9, book_id: 37, book_title: "تحفة الأحوذي", content: "شرح", part: 3, page: 11, number: null, tarf: "ش" }]
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(w.find(byId("services-text-ref")).text()).toBe("تحفة الأحوذي 3/11");
    expect(w.find(byId("services-text")).text()).toContain("شرح");
    expect(w.find(byId("services-commentary")).exists()).toBe(false);
  });

  it("lists the witnesses under the man each is from, with part, page and number, one from two men under each", async () => {
    const cards: Record<number, object> = {
      304718: { book_title: "المعجم الكبير", number: "3806 ", part: 4, page: 105 },
      209157: { book_title: "المطالب العالية", number: "1845 ", part: 9, page: 23 },
      101730: { book_title: "سنن أبي داود", number: null, part: 1, page: 168 },
    };
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("shawahed")
        : path === "/v1/hadith/{id}/witnesses" ? [{ narrator_id: 1764, hadith_ids: [304718, 209157] }, { narrator_id: 3783, hadith_ids: [101730, 209157] }]
        : path === "/v1/narrators/grades" ? [1764, 3783].map((id) => ({ id, grade: { grade: "companion", rank: 1, by: "ibn_hajar", from: null } }))
        : path === "/v1/narrators/names" ? [{ id: 1764, name: "خالد بن الوليد" }, { id: 3783, name: "أبو بكر الصديق" }]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map(Number).sort().map((id) => ({ id, book_id: 1, tarf: "ط", ...cards[id] }))
        : [],
      ),
    );
    const w = show(11);
    await flushPromises();
    const rows = w.findAll(".links > li").map((l) => [
      l.find(byId("services-witness-from")).exists() ? l.find(byId("services-witness-from")).text() : "",
      l.find(byId("services-link")).attributes("href"),
      l.find(byId("services-witness-place")).text(),
    ]);
    expect(rows).toEqual([
      ["خالد بن الوليد", "#/node/304718", "4/105 برقم 3806"],
      ["", "#/node/209157", "9/23 برقم 1845"],
      ["أبو بكر الصديق", "#/node/101730", "1/168"],
      ["", "#/node/209157", "9/23 برقم 1845"],
    ]);
    expect(w.findAll(byId("services-witness-narrator")).map((a) => a.attributes("href"))).toEqual(["#/narrator/1764", "#/narrator/3783"]);
  });

  it("gives each compared hadith the notes of its pairs, how its text stands to this one", async () => {
    // Abu Dawud 1 (node 89054): «بمعناه مطولا.» for 12293, «من غير ذكر هذا اللفظ.» for 12291; then the shapes of the data:
    // a blank note, a hadith compared twice with two notes (and once more with the first), the hadith itself, spaces
    const pair = (slave: number, note: string | null) => ({ slave, note, sort: 50 });
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("matn_comparison")
        : path === "/v1/matn-comparisons/{master}"
          ? [
              pair(12293, "بمعناه مطولا."),
              pair(12291, "من غير ذكر هذا اللفظ."),
              pair(700, " "),
              pair(701, "بمعناه مختصرا."),
              pair(701, "بنحوه."),
              pair(701, "بمعناه مختصرا."),
              pair(89054, "بمثله  مختصرا ."),
            ]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, book_title: "ك", tarf: "ط", number: null }))
        : [],
      ),
    );
    const w = show(89054);
    await flushPromises();
    // all of one rank: by id
    const links = w.findAll(byId("services-link"));
    expect(links.map((a) => a.attributes("href"))).toEqual(["#/node/700", "#/node/701", "#/node/12291", "#/node/12293", "#/node/89054"]);
    expect(links.map((a) => a.findAll(byId("services-comparison-note")).map((n) => n.text()))).toEqual([
      [],
      ["بمعناه مختصرا.", "بنحوه."],
      ["من غير ذكر هذا اللفظ."],
      ["بمعناه مطولا."],
      ["بمثله مختصرا."],
    ]);
    expect(links.map((a) => a.find(byId("services-comparison-self")).exists())).toEqual([false, false, false, false, true]);
    expect(w.find(byId("services-comparison-intro")).exists()).toBe(true);
  });

  it("lists the closest compared texts first (by the pair's sort, then id) on every page, not by book as the cards come", async () => {
    // 60 compared hadith, their pairs from the highest id down, «بمعناه مطولا.» (50), «بمثله.» (18), «بنحوه.» (30) in
    // turn; a second pair of the first with a closer rank counts not; the cards route gives a page by book and id
    const sorts = [50, 18, 30];
    const pairs = Array.from({ length: 60 }, (_, i) => ({ slave: 900 - i, note: "ن", sort: sorts[i % 3] ?? 0 }));
    const slaves = [...pairs].sort((a, b) => a.sort - b.sort || a.slave - b.slave).map((p) => p.slave);
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("matn_comparison")
        : path === "/v1/matn-comparisons/{master}" ? [...pairs, { slave: 900, note: "ن", sort: 18 }]
        : path === "/v1/nodes/cards"
          ? String(params.ids).split(",").map(Number).sort((a, b) => a - b).map((id) => ({ id, book_id: 1, book_title: "ك", tarf: "ط", number: null }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    const hrefs = (): (string | undefined)[] => w.findAll(byId("services-link")).map((a) => a.attributes("href"));
    expect(hrefs()).toEqual(slaves.slice(0, 50).map((id) => `#/node/${id}`));
    await w.find(byId("services-pager")).find("[data-page='2']").trigger("click");
    await flushPromises();
    expect(hrefs()).toEqual(slaves.slice(50).map((id) => `#/node/${id}`));
  });

  it("pages a long list of hadith and says how many there are", async () => {
    const ids = Array.from({ length: 450 }, (_, i) => i + 10);
    get.mockImplementation((path: string, params: { ids?: string }) =>
      Promise.resolve(
        path === "/v1/hadith/{id}/services" ? kinds("shawahed")
        : path === "/v1/hadith/{id}/witnesses" ? [{ narrator_id: 7, hadith_ids: ids }]
        : path === "/v1/nodes/cards" ? String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, book_title: "ك", tarf: "ط", number: null }))
        : [],
      ),
    );
    const w = show(5);
    await flushPromises();
    expect(w.findAll(byId("services-link"))).toHaveLength(50);
    const pager = w.find(byId("services-pager"));
    expect(pager.find(byId("pager-status")).text()).toBe("الصفحة 1 من 9 | 1–50 من 450");
    await pager.find("[data-page='9']").trigger("click");
    await flushPromises();
    // the last page's cards, asked for alone
    expect(get).toHaveBeenLastCalledWith("/v1/nodes/cards", { ids: ids.slice(400).join(",") });
    expect(w.findAll(byId("services-link")).map((a) => a.attributes("href"))).toEqual(ids.slice(400).map((id) => `#/node/${id}`));
  });
});
