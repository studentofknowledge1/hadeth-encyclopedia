import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import { prefs } from "../prefs";
import { criticismIn, forgetSoundness, moreSayings, onlySayings, type Soundness } from "../soundness";
import SoundnessLine from "./SoundnessLine.vue";

const call = vi.fn();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (...a: unknown[]) => call(...a),
}));

const at = (node_id: number, book_title: string, hadith_number: string | null, link_ids: number[] = []) =>
  ({ node_id, book_id: 1, book_title, part: 6, page: 169, hadith_number, link_ids });
const said = (id: number, more: Partial<Soundness> = {}): Soundness =>
  ({ id, in_sahih: false, origins: [], rulings: [], others: 0, others_by: null, objection: null, others_all_object: false, more: [], ...more });
const muslim = at(18222, "صحيح مسلم", " 2132 ");
const own = { scholar_id: 7, scholar_name: "الترمذي", text: "هذا حديث حسن غريب", source: at(3, "جامع الترمذي", "2833"), route: null };
const others = { scholar_id: 7, scholar_name: "ابن حجر", text: "إسناده ضعيف", source: at(90, "فتح الباري شرح صحيح البخاري لابن حجر", null, [7]), route: null };

const rows: Soundness[] = [
  said(1, { in_sahih: true, origins: [{ place: muslim, whole: false }] }),
  said(2, { origins: [{ place: at(9, "صحيح البخاري", "374"), whole: true }, { place: muslim, whole: true }], others: 1, others_by: "الدارقطني" }),
  said(3, { rulings: [own, others], others: 3 }),
  said(4, { rulings: [{ ...own, route: at(3, "جامع الترمذي", "2833") }], more: [others, others] }),
  said(5),
  said(6, { origins: [{ place: at(9, "صحيح البخاري", "374"), whole: true }, { place: muslim, whole: false }] }),
  said(7, { rulings: [own], others: 5, objection: at(7, "جامع الترمذي", "1") }),
  said(8, { origins: [{ place: muslim, whole: true }], others: 1, others_by: "الدارقطني", objection: at(8, "سنن أبي داود", "2") }),
  said(9, { rulings: [{ ...own, route: at(3, "جامع الترمذي", "2833") }], objection: at(77, "سنن أبي داود", "4195") }),
];

async function line(hadith: number, place: "text" | "hit" | "book" = "text") {
  const w = mount(SoundnessLine, { props: { hadith, place, book: "صحيح البخاري" } });
  await settle();
  return w;
}
async function settle(): Promise<void> {
  await new Promise((r) => setTimeout(r, 0));
  await flushPromises();
}
const words = (w: { text: () => string }): string => w.text().replace(/\s+/g, " ").trim();

describe("SoundnessLine", () => {
  beforeEach(() => {
    forgetSoundness();
    prefs.digits = "latin";
    call.mockReset();
    call.mockImplementation((_path: string, q: { ids: string }) =>
      Promise.resolve(rows.filter((r) => q.ids.split(",").includes(String(r.id)))));
  });

  it("says that a text is in one of the two, and where it is in the other", async () => {
    expect(words(await line(1))).toBe("في صحيح البخاري، أحد الصحيحين · وهو بلفظ قريب في صحيح مسلم 2132");
    // beside a hit's book: two words, and no line under it
    expect(words(await line(1, "book"))).toBe("أحد الصحيحين");
    expect(words(await line(1, "hit"))).toBe("");
    expect(words(await line(2, "book"))).toBe("");
  });

  it("names the origin with a link that opens it, and how near its words are", async () => {
    const w = await line(2, "hit");
    expect(words(w)).toBe("أصله في صحيح البخاري 374 وصحيح مسلم 2132 · فيه قول: الدارقطني");
    expect(w.findAll(byId("soundness-origin-ref"))[1]?.attributes("href")).toBe("#/node/18222");
    expect(words(await line(6))).toBe("أصله في صحيح البخاري 374 وبلفظ قريب في صحيح مسلم 2132");
  });

  it("gives a scholar's words whole, with the source, and those who differ together", async () => {
    const w = await line(3);
    const [first, second] = w.findAll(byId("soundness-ruling"));
    // said after this very text: the source is what is read
    expect(first?.text()).toBe("الترمذي: هذا حديث حسن غريب");
    expect(words(second!)).toBe("ابن حجر: إسناده ضعيف (فتح الباري شرح صحيح البخاري… 6/169)");
    expect(second?.get(byId("soundness-source")).attributes("href")).toBe("#/node/90/7");
    expect(words(w.get(byId("soundness-sayings")))).toBe("و3 أقوال أخرى");
    await w.get(byId("soundness-sayings")).trigger("click");
    expect(w.emitted("sayings")).toEqual([[3]]);
  });

  it("says when a ruling is on another route, and shows the rest of them on a click", async () => {
    const w = await line(4);
    expect(words(w.get(byId("soundness-ruling")))).toBe("على رواية أخرى، في جامع الترمذي 2833، الترمذي: هذا حديث حسن غريب");
    expect(words(w.get(byId("soundness-more")))).toBe("وقولان آخران على رواياته");
    await w.get(byId("soundness-more")).trigger("click");
    expect(w.findAll(byId("soundness-ruling"))).toHaveLength(3);
    expect(w.find(byId("soundness-more")).exists()).toBe(false);
  });

  it("says that there is criticism among the sayings it only counts", async () => {
    expect(words(await line(7))).toMatch(/ · و5 أقوال أخرى، في بعضها نقد$/);
    expect(words(await line(8, "hit"))).toBe("أصله في صحيح مسلم 2132 · فيه قول: الدارقطني، فيه نقد لهذه الرواية");
    // on a route of it: the click asks for what is said of that route
    const w = await line(9, "hit");
    expect(words(w)).toMatch(/الترمذي: هذا حديث حسن غريب · ونقد على رواية سنن أبي داود 4195$/);
    await w.get(byId("soundness-criticised")).trigger("click");
    expect(w.emitted("sayings")).toEqual([[77]]);
    expect([1, 2, 3, 11].map((n) => criticismIn(n))).toEqual(["فيه نقد", "منهما نقد", "في بعضها نقد", "في بعضها نقد"]);
    expect([1, 2, 3, 11].map((n) => criticismIn(n, false, true))).toEqual(["فيه نقد", "كلاهما نقد", "كلها نقد", "كلها نقد"]);
    expect([1, 2, 3].map((n) => criticismIn(n, true))).toEqual(["فيه نقد لهذه الرواية", "منهما نقد لهذه الرواية", "في بعضها نقد لهذه الرواية"]);
  });

  it("says quietly under a text that our books have no ruling, and nothing under a hit", async () => {
    expect(words(await line(5))).toBe("لا حكم عليه في كتبنا");
    expect((await line(5, "hit")).find("p").exists()).toBe(false);
    // no hadith (a heading), or a request that failed: no line at all
    expect((await line(99)).find("p").exists()).toBe(false);
    call.mockRejectedValueOnce(new Error("no"));
    expect((await line(6)).find("p").exists()).toBe(false);
    expect(words(await line(6))).toContain("أصله");
  });

  it("asks for the lines of a page in one request, and once", async () => {
    const page = mount({ components: { SoundnessLine }, template: `<div><SoundnessLine v-for="i in 6" :key="i" :hadith="i" /><SoundnessLine :hadith="1" place="book" /></div>` });
    await settle();
    expect(call.mock.calls).toEqual([["/v1/hadith/soundness", { ids: "1,2,3,4,5,6" }]]);
    await line(3);
    expect(call).toHaveBeenCalledTimes(1);
    page.unmount();
  });

  it("follows the hadith shown, and a late answer of an earlier one is dropped", async () => {
    const w = await line(2);
    await w.setProps({ hadith: 5 });
    await w.setProps({ hadith: 3 });
    await settle();
    expect(w.text()).toContain("الترمذي");
    expect(w.text()).not.toContain("لا حكم");
  });

  it("counts in the digits chosen, and as the language counts", () => {
    prefs.digits = "arabic";
    expect([1, 2, 3, 10, 11, 100, 103].map(moreSayings)).toEqual([
      "قول آخر", "قولان آخران", "٣ أقوال أخرى", "١٠ أقوال أخرى", "١١ قولا آخر", "١٠٠ قولا آخر", "١٠٣ أقوال أخرى",
    ]);
    expect([onlySayings(1, "الهيثمي"), onlySayings(2, null), onlySayings(4, null)]).toEqual([
      "فيه قول: الهيثمي", "فيه قولان للعلماء", "فيه ٤ أقوال للعلماء",
    ]);
  });
});
