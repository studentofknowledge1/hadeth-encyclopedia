import { mount } from "@vue/test-utils";
import { flushPromises } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import { prefs } from "../prefs";
import { keepOnLine } from "../text";
import { forgetIndexKinds, indexKinds } from "../vocabulary";
import PieceText from "./PieceText.vue";

const get = vi.fn((...[path]: [string, unknown?]) =>
  Promise.resolve(
    path === "/v1/index-kinds"
      ? [
          { id: 1, title: "فهارس", parent_id: 0, tag: "" },
          { id: 3, title: "أعلام", parent_id: 1, tag: "" },
          { id: 4, title: "رجل", parent_id: 3, tag: "علم_رجل" },
        ]
    : path === "/v1/attribute-nodes" ? [10, 11, 12]
    : path === "/v1/narrators/grades" ? [{ id: 5361, grade: { grade: "thiqa", rank: 2, by: "ibn_hajar", from: null } }]
    : path === "/v1/lexicons/{lexicon}/items/{item}/texts" ? [{ id: 1, book_id: 2, book_title: "النهاية", content: "الصلصلة: &quot;صوت الحديد&quot;" }]
    : [],
  ),
);
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (path: string, params?: unknown) => get(path, params) }));

const hadith =
  '<مسألة><رقم_حديث نوع="مطبوع">2 </رقم_حديث><حديث>' +
  '<مصطلح_صيغ><صيغة_تحديث>حَدَّثَنَا </صيغة_تحديث></مصطلح_صيغ><راوي اسم="مالك" ربط="5361">مَالِكٌ </راوي>' +
  '<مصطلح_متون><متن>أَنَّ <غريب ربط="8130">صَلْصَلَةِ </غريب>الْجَرَسِ<الصفحات جزء="1" صفحة="7"/></متن></مصطلح_متون>' +
  "</حديث></مسألة>";

function show(content: string) {
  return mount(PieceText, { props: { content, reader: true } });
}

describe("PieceText", () => {
  it("marks the passages asked for by their link, a scholar's saying only, not a matn of the same number", () => {
    const entry =
      '<مسألة>قال : <متن ربط="470172713" نوع="مرفوع">أخذت تمرة</متن>. ' +
      '<نقد ربط="470172713" نوع="الراوي">وقال <علم ربط="1061" نوع="ناقد">ثعلبة </علم>: شهدت الحسن</نقد>. ' +
      '<قول ربط="12" نوع="المصنف">مات سنة خمسين</قول></مسألة>';
    const w = mount(PieceText, { props: { content: entry, reader: true, passages: [470172713] } });
    const marked = w.findAll('[data-robotframework-id="viewer-passage"]');
    expect(marked.map((m) => m.text())).toEqual(["وقال ثعلبة : شهدت الحسن"]);
    expect(show(entry).find(".passage").exists()).toBe(false);
  });

  it("marks a matn asked for when no saying of the text carries its link: a service text's passage on a hadith", () => {
    const sira = '<مسألة>قال: <متن ربط="81002621" نوع="مرفوع">أول ما بدئ به</متن>. <قول ربط="5" نوع="المصنف">قال</قول></مسألة>';
    const w = mount(PieceText, { props: { content: sira, passages: [81002621] } });
    expect(w.findAll('[data-robotframework-id="viewer-passage"]').map((m) => m.text())).toEqual(["أول ما بدئ به"]);
  });

  it("marks a compiler's judgment after his hadith («نقد_الراوي»), as a judgment's reference asks", () => {
    // جامع الترمذي, hadith 3185: the judgment 187's passage
    const judged =
      '<حديث><متن ربط="4034881">إن لك رحما سأبلها ببلالها</متن></حديث>. <قول ربط="4034884" نوع="المصنف"><قول ربط="4034883" ' +
      'نوع="حكم"><نقد_الراوي ربط="4034882">هذا حديث <مصطلح ربط=" 182 ">حسن غريب</مصطلح></نقد_الراوي>من هذا الوجه</قول>.</قول>';
    const w = mount(PieceText, { props: { content: judged, reader: true, passages: [4034882] } });
    expect(w.findAll('[data-robotframework-id="viewer-passage"]').map((m) => m.text())).toEqual(["هذا حديث حسن غريب"]);
  });

  it("marks a scholar's saying on a topic of the hadith sciences («قول_عالم»), as its reference asks", () => {
    // مقدمة ابن الصلاح 1/265 (node 746467): Ahmad's saying on topic 3
    const said =
      'وَإِلَى غَيْرِ صَحِيحٍ . <قول_عالم ربط="70001001">وَكَمَا بَلَغَنَا عَنْ <الناقد ربط="484">أَحْمَدَ بْنِ حَنْبَلٍ </الناقد>' +
      'أَنَّهُ قَالَ : <نقد_الراوي ربط="3">أَرْبَعَةُ أَحَادِيثَ</نقد_الراوي></قول_عالم> . بعده';
    const w = mount(PieceText, { props: { content: said, reader: true, passages: [70001001] } });
    expect(w.findAll('[data-robotframework-id="viewer-passage"]').map((m) => m.text())).toEqual([
      "وَكَمَا بَلَغَنَا عَنْ أَحْمَدَ بْنِ حَنْبَلٍ أَنَّهُ قَالَ : أَرْبَعَةُ أَحَادِيثَ",
    ]);
  });

  it("puts each narrator's grade before his name, the dot of the chain tree", async () => {
    const w = show(hadith);
    await flushPromises();
    expect(w.find('[data-robotframework-id="text-narrator-5361"] .gdot').attributes("data-grade")).toBe("thiqa");
  });

  it("draws a narrator the data tags twice, one inside the other, as one link with one dot (Muslim 2798's مسروق)", async () => {
    const w = show('<حديث><راوي اسم="مالك" ربط="5361"><راوي اسم="مالك" ربط="5361" نوع="أعلى_موقوف">مَالِكٌ </راوي></راوي></حديث>');
    await flushPromises();
    expect(w.findAll('[data-robotframework-id="text-narrator-5361"]')).toHaveLength(1);
    expect(w.findAll(".gdot")).toHaveLength(1);
    expect(w.text()).toContain("مَالِكٌ");
  });

  it("draws nothing of the chain the data rebuilds after the text (Muslim 1907: a row of dots and brackets)", async () => {
    const w = show(
      hadith +
        '<متن_مخفي ربط="1" نص="أَنَّ صَلْصَلَةِ الْجَرَسِ"/><سند_مخفي><صيغة_تحديث نص="حَدَّثَنَا"/>' +
        '<راوي ربط="5361" نص="مَالِكٌ ،"/>( <تكشيف نص="ح" نوع="تحويل_سند"/>) <نص_مخفي نص="كُلُّهُمْ"/>، </سند_مخفي>',
    );
    await flushPromises();
    expect(w.findAll('[data-robotframework-id="text-narrator-5361"]')).toHaveLength(1);
    expect(w.findAll(".gdot")).toHaveLength(1);
    expect(w.text()).not.toMatch(/[(،]/);
  });

  it("separates the chain of narrators from the text of the hadith", () => {
    const w = show(hadith);
    expect(w.find(".isnad").text()).toContain("مَالِكٌ");
    expect(w.find(".matn").text()).toContain("الْجَرَسِ");
    expect(w.find(".isnad").text()).not.toContain("الْجَرَسِ");
  });

  it("does not repeat the number of the hadith in the text", () => {
    expect(show(hadith).text()).not.toMatch(/^\s*2/);
  });

  it("marks the words of transmission and the page break", () => {
    const w = show(hadith);
    expect(w.find(".sigha").text()).toContain("حَدَّثَنَا");
    expect(w.find(".pg").text()).toBe("ص 7");
  });

  it("makes narrators links and rare words clickable", async () => {
    const w = show(hadith);
    await w.find('[data-robotframework-id="text-narrator-5361"]').trigger("click");
    expect(w.emitted("link")?.[0]).toEqual(["راوي", 5361]);
    expect(w.find(".term").exists()).toBe(true);
  });

  it("marks the words said, by their places in the text as stored, and no other", async () => {
    const marked = (content: string, ...words: string[]) => {
      const marks = words.map((w) => ({ start: content.indexOf(w), end: content.indexOf(w) + w.length, word: 0 })).sort((a, b) => a.start - b.start);
      const w = mount(PieceText, { props: { content, marks } });
      expect(w.text()).toBe(mount(PieceText, { props: { content } }).text());
      return w.findAll("mark").map((m) => m.text());
    };
    const text = '<مسألة>قال <راوي ربط="5" نوع="رواة_الحديث">الليث ، </راوي>إلا <متن>تعالى إلى، البيت</متن></مسألة>';
    expect(marked(text, "إلى", "الليث")).toEqual(["الليث", "إلى"]);
    expect(marked("تعالى إلى البيت", "إلى")).toEqual(["إلى"]);
    expect(marked("<a>تعالى إلى البيت", "إلى")).toEqual(["إلى"]);
  });

  it("shows plain text and survives broken markup", () => {
    expect(show("نص عادي").text()).toBe("نص عادي");
    expect(show("<a>نص").text()).toContain("نص");
  });

  it("shows the page marks that follow one another as one range", () => {
    const w = show('<مسألة>نص<الصفحات جزء="1" صفحة="8"/><الصفحات جزء="1" صفحة="9"/><الصفحات جزء="1" صفحة="10"/></مسألة>');
    expect(w.findAll(".pg")).toHaveLength(1);
    expect(w.find(".pg").text()).toMatch(/^ص (8|٨)–(10|١٠)$/);
    expect(show('<مسألة>نص<الصفحات جزء="1" صفحة="8"/></مسألة>').find(".pg").text()).toMatch(/^ص (8|٨)$/);
  });

  it("gives each bracket its own run so it is mirrored right between Arabic words", () => {
    const w = show("<مسألة>فِيهِ ( خَبَرَ ) الْأَوَّلِينَ</مسألة>");
    expect(w.findAll(".br").map((b) => b.text())).toEqual(["(", ")"]);
    expect(w.text()).toContain("( خَبَرَ )");
  });

  it("mounts no popover until a word is opened, then reads what the lexicon says", async () => {
    const w = mount(PieceText, { props: { content: hadith }, attachTo: document.body });
    expect(w.find(".term-pop").exists()).toBe(false);
    await w.find(".term").trigger("click");
    await flushPromises();
    expect(w.find(".term-pop").attributes("popover")).toBe("auto");
    // the entry is the lexicon's markup: its entities read as their characters (a quote, not `&quot;`)
    expect(document.body.textContent).toContain('"صوت الحديد"');
    expect(document.body.textContent).not.toContain("&quot;");
    expect(get).toHaveBeenCalledWith("/v1/lexicons/{lexicon}/items/{item}/texts", { lexicon: 1, item: 8130 });
    w.unmount();
  });

  it("opens a name of a person in the index its tag belongs to, by the data's index kinds", async () => {
    forgetIndexKinds();
    await indexKinds();
    const w = mount(PieceText, {
      props: { content: '<مسألة>قال <علم_رجل ربط="21692">البخاري</علم_رجل></مسألة>' },
      attachTo: document.body,
    });
    await w.find(".term").trigger("keydown", { key: " " });
    await flushPromises();
    expect(document.body.textContent).toContain("يرد في 3 موضعًا");
    expect(document.querySelector(".term-pop .open")).not.toBeNull();
    w.unmount();
  });

  it("draws the book's own digits as the app's and its page marks and popover as the app's own", async () => {
    prefs.digits = "arabic";
    forgetIndexKinds();
    await indexKinds();
    const w = mount(PieceText, {
      props: { content: '<مسألة>( 1 ) كِتَاب بدْءِ الْوحْيِ <الصفحات جزء="1" صفحة="7"/>1 - قال <علم_رجل ربط="21692">البخاري</علم_رجل></مسألة>' },
      attachTo: document.body,
    });
    const watch = keepOnLine(document.body);
    expect(w.attributes("data-digits")).toBe("book");
    expect(w.find(".pg").attributes("data-digits")).toBe("app");
    expect(w.text()).toContain("( ١ ) كِتَاب");
    expect(w.text()).toContain("١ - قال");
    await w.find(".term").trigger("click");
    await flushPromises();
    expect(w.find(".term-pop").attributes("data-digits")).toBe("app");
    expect(w.find(".term-pop strong").attributes("data-digits")).toBe("book");
    watch.disconnect();
    prefs.digits = "latin";
    w.unmount();
  });

  /** The paragraphs drawn: the text cut at the spaces between them. */
  const paragraphs = (w: ReturnType<typeof show>): string[] => {
    const at = w.element.cloneNode(true) as HTMLElement;
    for (const gap of Array.from(at.querySelectorAll(".par"))) gap.replaceWith("¶");
    return (at.textContent ?? "").split("¶").map((x) => x.trim());
  };

  it("shows a commentary in the paragraphs of its source, one space for breaks in a row, none first or last", () => {
    const w = show('<مسألة><نه/><متن>لا يحل</متن><نه/> .<شرح><نه/><نه/>قوله : ( لا يحل ) نهي .<نه/><علم_رجل ربط="1">مالك</علم_رجل> قال به<نه/></شرح><نه/></مسألة>');
    expect(paragraphs(w)).toEqual(["لا يحل .", "قوله : ( لا يحل ) نهي .", "مالك قال به"]);
    expect(w.findAll(".said").map((x) => x.text())).toEqual(["قوله : ( لا يحل )"]);
    expect(w.find(".matn .par, .term .par").exists()).toBe(false);
  });

  it("bolds no word outside a commentary", () => {
    expect(show("<مسألة>قوله : ( لا يحل ) نهي</مسألة>").find(".said").exists()).toBe(false);
  });

  it("says the page a paragraph begins on at its start, and the pages after the last words on their line", () => {
    const w = show('<مسألة>أول<نه/><الصفحات جزء="1" صفحة="7"/>ثان<نه/><الصفحات جزء="1" صفحة="8"/></مسألة>');
    expect(paragraphs(w)).toEqual(["أول", "ص 7ثانص 8"]);
  });

  it("draws the lines of a poem, their halves side by side; an uneven number of halves one under the other", () => {
    const poem = (n: number): string => `<مسألة>قال<نه/><شعر>${Array.from({ length: n }, (_, i) => `<شطر_بيت>شطر${i}</شطر_بيت>`).join("<نه/>")}</شعر><نه/>انتهى</مسألة>`;
    const even = show(poem(4));
    expect(even.findAll(".bayt").map((b) => b.findAll(".shatr").length)).toEqual([2, 2]);
    expect(even.find(".poem .par").exists()).toBe(false);
    expect(show(poem(3)).findAll(".bayt").map((b) => b.findAll(".shatr.alone").length)).toEqual([1, 1, 1]);
  });

  it("puts the edition's notes after the text, each with its number, said on its place in the text too", () => {
    const w = show('<مسألة>نص <هامش ID="1"/>الحديث<Margin><FootNote ID="1">في نسخة: كذا</FootNote></Margin></مسألة>');
    expect(w.find(".note-at").text()).toBe("1");
    expect(w.find(".note-at").attributes("title")).toBe("في نسخة: كذا");
    expect(w.findAll(".note-line").map((x) => x.text())).toEqual(["1 في نسخة: كذا"]);
    w.find(".notes").element.remove();
    expect(w.text().replace(/\s+/g, " ")).toBe("نص 1الحديث");
  });

  it("tells the words of the Quran in a commentary, not in a hadith", () => {
    const verse = 'قال تعالى : <قرآن><آية ربط="1">قُلْ هُوَ</آية></قرآن>';
    expect(show(`<مسألة><شرح>${verse}</شرح></مسألة>`).find(".quran").text()).toBe("قُلْ هُوَ");
    expect(show(`<مسألة>${verse}</مسألة>`).find(".quran").exists()).toBe(false);
  });

  it("says beside a word it does not mark what was asked of the lexicon for it", async () => {
    const w = mount(PieceText, { props: { content: "<متن>الجعظري</متن>" }, attachTo: document.body });
    const read = vi.fn(() => Promise.resolve([{ id: 9, content: "الفظ الغليظ", book_id: 0, links: [] }]));
    const at = { isConnected: true, getBoundingClientRect: () => new DOMRect(1, 2, 3, 4) };
    w.element.dispatchEvent(new CustomEvent("meaning", { detail: { word: "الجعظري", at, read } }));
    await flushPromises();
    expect(w.find(".term-pop strong").text()).toBe("الجعظري");
    expect(w.find(".term-pop .entry-text").text()).toBe("الفظ الغليظ");
    w.unmount();
  });
});
