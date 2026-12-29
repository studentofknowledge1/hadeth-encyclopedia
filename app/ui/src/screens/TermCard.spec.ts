import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import { card, CLOSE_AFTER, forgetCards, OPEN_AFTER } from "../narratorCard";
import { watchPointer } from "../still";
import { definitionsIn, forgetTermCards } from "../termCard";
import NarratorCard from "./NarratorCard.vue";
import TermCard from "./TermCard.vue";
import TermText from "./TermText.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

const def = (link: string, text: string): string => `<شرح_مصطلح ربط="${link}">${text}</شرح_مصطلح>`;
const word = (link: string, text: string): string => `<مصطلح ربط="${link}">${text}</مصطلح>`;

// the texts of the data, cut short
const NODES: Record<number, { book_title: string; content: string }> = {
  746343: { book_title: "مقدمة ابن الصلاح", content: `<مسألة>النوع السابع: معرفة ${def(" 56 ", `${word(" 56 ", "الموقوف ")}وهو ما يروى عن الصحابة رضي الله عنهم من أقوالهم`)}.</مسألة>` },
  746645: { book_title: "نخبة الفكر", content: `<مسألة>${def(" 54 ", `وهو ما تنتهي إليه غاية الإسناد هو ${word(" 54 ", "المرفوع")}`)}. والثاني ${def(" 56 ", `${word(" 56 ", "الموقوف")} ، وهو ما انتهى إلى الصحابي`)}</مسألة>` },
  832675: { book_title: "فتح المغيث", content: `<مسألة>( وسم ${def(" 56 ", "( بالموقوف ما قصرته بصاحب )")}</مسألة>` },
  746634: { book_title: "نخبة الفكر", content: `<مسألة>${def(" 37 ", `فإن سمي الراوي وانفرد راو واحد بالرواية عنه فهو ${word(" 37 ", "مجهول العين")}`)}. أو ${def(" 38 ", `إن روى عنه اثنان فصاعدا ولم يوثق فهو مجهول الحال ، وهو ${word(" 38 ", "المستور")}`)}.</مسألة>` },
  746638: { book_title: "نخبة الفكر", content: `<مسألة>${def(" 48 ", "إن كان سوء الحفظ طارئا على الراوي ، فهذا هو المختلط")}</مسألة>` },
};

describe("the definitions marked in a text", () => {
  it("are those of the term asked for, several of a text, its number among others, spaces around it", () => {
    const text = `<مسألة>أ ${def(" 14 ", "( <طرف_آخر>وَالْمُنْكَرُ</طرف_آخر> ) الْفَرْدُ")} ب ${def(" 13 ", "الشاذ")} ج ${def("71 14 73", "راويه &quot;ضعيف&quot;")}</مسألة>`;
    expect(definitionsIn(text, 14)).toEqual(["( وَالْمُنْكَرُ ) الْفَرْدُ", 'راويه "ضعيف"']);
    expect(definitionsIn(text, 1)).toEqual([]);
    expect(definitionsIn(text, 7)).toEqual([]);
  });

  it("hold those of another term in them, and one of the same term is not given twice", () => {
    const text = `<مسألة>${def(" 23 ", `ما ${def(" 24 ", `أعضله ${def(" 23 ", "المرسل")}`)} قال`)}</مسألة>`;
    expect(definitionsIn(text, 23)).toEqual(["ما أعضله المرسل قال"]);
    expect(definitionsIn(text, 24)).toEqual(["أعضله المرسل"]);
  });

  it("break their lines as the book does, and are none in a text that is not whole", () => {
    expect(definitionsIn(`<مسألة>${def(" 9 ", "الغريب . <نه/> ما تفرد به واحد")}</مسألة>`, 9)).toEqual(["الغريب .\nما تفرد به واحد"]);
    expect(definitionsIn(`<مسألة>${def(" 9 ", "الغريب")}`, 9)).toEqual([]);
  });
});

describe("TermCard", () => {
  let shown: VueWrapper;
  let text: VueWrapper;
  let stop: () => void;
  const the = (id: string) => shown.find(byId(id));
  let x = 0;
  const move = () => window.dispatchEvent(new MouseEvent("pointermove", { clientX: ++x }));
  const rest = async (id: string) => {
    move();
    await text.find(byId(id)).trigger("mouseenter");
    await vi.advanceTimersByTimeAsync(OPEN_AFTER);
    await flushPromises();
  };
  const key = async (k: string) => {
    (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true }));
    await flushPromises();
  };
  const focused = () => document.activeElement?.getAttribute("data-node") ?? document.activeElement?.getAttribute("data-robotframework-id");

  beforeEach(() => {
    vi.useFakeTimers();
    forgetTermCards();
    forgetCards();
    stop = watchPointer();
    open.mockReset();
    get.mockReset();
    get.mockImplementation((_: string, { id }: { id: number }) =>
      NODES[id] ? Promise.resolve({ id, part_num: 1, page_num: 46, ...NODES[id] }) : Promise.reject(new Error("none")),
    );
    shown = mount(TermCard, { attachTo: document.body });
    text = mount(TermText, { props: { text: "يرويه موقوفا، وقد اختلط" }, attachTo: document.body });
  });
  afterEach(() => {
    shown.unmount();
    text.unmount();
    stop();
    vi.useRealTimers();
  });

  it("shows the only definition at once, with its place in the book, and reads it once", async () => {
    expect(text.find(byId("term-48")).attributes("title")).toBeUndefined();
    await text.find(byId("term-48")).trigger("mouseenter");
    await flushPromises();
    expect(the("term-card").exists()).toBe(false);
    await rest("term-48");
    expect(the("term-card-name").text()).toBe("المختلط");
    expect(the("term-card-text").text()).toBe("إن كان سوء الحفظ طارئا على الراوي ، فهذا هو المختلط");
    expect(the("term-card-ref").text()).toBe("نخبة الفكر 1/46");
    expect(the("term-card-back").exists()).toBe(false);
    await key("Escape");
    expect(the("term-card").exists()).toBe(false);
    await rest("term-48");
    expect(get).toHaveBeenCalledTimes(1);
    await the("term-card-ref").trigger("click");
    expect(open).toHaveBeenCalledWith("/node/746638/48");
    expect(the("term-card").exists()).toBe(false);
  });

  it("tells the unknown in person from the unknown in state, of the one text that defines both", async () => {
    await text.setProps({ text: "هذا مجهول العين، وذاك مجهول الحال" });
    await rest("term-37");
    expect(the("term-card-text").text()).toBe("فإن سمي الراوي وانفرد راو واحد بالرواية عنه فهو مجهول العين");
    await rest("term-38");
    expect(the("term-card-text").text()).toBe("إن روى عنه اثنان فصاعدا ولم يوثق فهو مجهول الحال ، وهو المستور");
  });

  it("asks which of several, shows the one chosen, and goes back to them", async () => {
    await rest("term-56");
    expect(the("term-card-ask").text()).toBe("عرّفه أكثر من كتاب، فاختر:");
    expect(the("term-card-text").exists()).toBe(false);
    const choices = shown.findAll(byId("term-card-choice"));
    expect(choices.map((c) => c.find(".book").text())).toEqual(["مقدمة ابن الصلاح 1/46", "نخبة الفكر 1/46", "فتح المغيث 1/46"]);
    expect(choices[1].find(".words").text()).toBe("الموقوف ، وهو ما انتهى إلى الصحابي");
    await choices[1].trigger("click");
    await flushPromises();
    expect(the("term-card-text").text()).toBe("الموقوف ، وهو ما انتهى إلى الصحابي");
    expect(the("term-card-ref").text()).toBe("نخبة الفكر 1/46");
    await the("term-card-back").trigger("click");
    await flushPromises();
    expect(shown.findAll(byId("term-card-choice"))).toHaveLength(3);
    await the("term-card-open").trigger("click");
    expect(open).toHaveBeenCalledWith("/reference/terms/56");
  });

  it("says so when the texts are of one book", async () => {
    get.mockImplementation((_: string, { id }: { id: number }) => Promise.resolve({ id, part_num: 1, page_num: 2, ...NODES[id], book_title: "كتاب" }));
    await rest("term-56");
    expect(the("term-card-ask").text()).toBe("عرّفه الكتاب في أكثر من موضع، فاختر:");
  });

  it("is gone through by the keyboard: into it, over the choices, one chosen, back, out", async () => {
    (text.find(byId("term-56")).element as HTMLElement).focus();
    await flushPromises();
    expect(the("term-card").exists()).toBe(true);
    // jsdom opens no popover, and gives the keyboard to nothing in a closed one
    the("term-card").element.removeAttribute("popover");
    await key("ArrowDown");
    expect(focused()).toBe("746343");
    await key("ArrowDown");
    expect(focused()).toBe("746645");
    await key("ArrowUp");
    await key("ArrowUp");
    expect(focused()).toBe("term-56");
    await key("ArrowDown");
    await key("ArrowDown");
    // Enter on a button is its click
    (document.activeElement as HTMLElement).click();
    await flushPromises();
    await vi.advanceTimersByTimeAsync(CLOSE_AFTER * 2);
    expect(the("term-card-text").text()).toContain("ما انتهى إلى الصحابي");
    expect(focused()).toBe("term-card-back");
    (document.activeElement as HTMLElement).click();
    await flushPromises();
    expect(focused()).toBe("746645");
    await key("Escape");
    expect(the("term-card").exists()).toBe(false);
    expect(focused()).toBe("term-56");
  });

  it("stays while the pointer is over it, closes when it is left, and with the page's scroll", async () => {
    await rest("term-56");
    await text.find(byId("term-56")).trigger("mouseleave");
    await the("term-card").trigger("mouseenter");
    await vi.advanceTimersByTimeAsync(CLOSE_AFTER * 2);
    expect(the("term-card").exists()).toBe(true);
    the("term-card").find("ul").element.dispatchEvent(new Event("scroll"));
    await flushPromises();
    expect(the("term-card").exists()).toBe(true);
    move();
    await the("term-card").trigger("mouseleave");
    await vi.advanceTimersByTimeAsync(CLOSE_AFTER);
    expect(the("term-card").exists()).toBe(false);
    await rest("term-56");
    document.body.dispatchEvent(new Event("scroll"));
    await flushPromises();
    expect(the("term-card").exists()).toBe(false);
  });

  it("says when the definitions cannot be read, and reads them again the next time", async () => {
    get.mockRejectedValue(new Error("x"));
    await rest("term-48");
    expect(the("term-card-failed").text()).toBe("تعذّرت قراءة التعريف.");
    await key("Escape");
    get.mockResolvedValue({ id: 746638, ...NODES[746638] });
    await rest("term-48");
    expect(the("term-card-text").exists()).toBe(true);
  });

  it("keeps the narrator's card it is opened from, and leaves it too when it is left for the page", async () => {
    const narrator = mount(NarratorCard);
    card.id = 7;
    card.narrator = { id: 7, name: "عطاء", grade: null, rank_ibn_hajar: "صدوق اختلط", sahih_words: [] } as never;
    await flushPromises();
    await rest("term-48");
    const [from, to] = [narrator.find(byId("narrator-card")), the("term-card")];
    await from.trigger("mouseleave", { relatedTarget: to.element });
    await to.trigger("mouseenter");
    await vi.advanceTimersByTimeAsync(CLOSE_AFTER * 2);
    expect(card.id).toBe(7);
    await to.trigger("mouseleave", { relatedTarget: document.body });
    await vi.advanceTimersByTimeAsync(CLOSE_AFTER);
    expect(card.id).toBeNull();
    expect(the("term-card").exists()).toBe(false);
    narrator.unmount();
  });
});
