import { describe, expect, it } from "vitest";
import { filterable, filterBy, filterNear, fold, forms, has } from "./arabic";

describe("arabic", () => {
  it("folds harakat and the forms of alef, ya and ta marbuta", () => {
    expect(fold("إِبْرَاهِيمُ")).toBe("ابراهيم");
    expect(fold("الْجَنَّةِ")).toBe("الجنه");
    expect(fold("موسى")).toBe("موسي");
  });

  it("finds all the words typed, in any order, without vowels", () => {
    expect(has("آدم بن أبي إياس", "ادم اياس")).toBe(true);
    expect(has("الْحَمْدُ لِلَّهِ", "الحمد")).toBe(true);
    expect(has("آدم بن علي", "سليمان")).toBe(false);
    expect(has("أي شيء", "")).toBe(true);
    expect(has(null, "ا")).toBe(false);
  });

  it("filters a list folded once: every word, in any of an item's texts", () => {
    const list = filterable(
      [
        { name: "إِبْرَاهِيمُ بن يزيد", place: "الكوفة" },
        { name: "آدم بن أبي إياس", place: null },
      ],
      (p) => [p.name, p.place],
    );
    expect(filterBy(list, "ابراهيم الكوفه").map((p) => p.place)).toEqual(["الكوفة"]);
    expect(filterBy(list, "  ")).toHaveLength(2);
    expect(filterBy(list, "مكة")).toHaveLength(0);
    expect(filterBy(filterable(["موسى"], (x) => x), "موسي")).toEqual(["موسى"]);
  });

  // the names «سليمان بن زياد» found, in the list's (alphabetical) order
  const found = [
    "زياد بن سليم ، ويقال : ابن سليمان ، ويقال: ابن سلمى",
    "سليمان بن زياد",
    "عبد الغفار بن داود بن مهران بن زياد بن رداد بن ربيعة بن سليمان بن عمير",
    "عبد الله بن الحكم بن أبي زياد : سليمان ، وقد ينسب إلى جده",
    "عبد الله بن زياد بن سليمان بن سمعان ، وقد ينسب إلى جده",
    "محمد بن يحيى بن سليمان بن زيد بن زياد",
    "غوث بن سليمان بن زياد",
    "سليمان بن زياد بن عبد الرحمن الثقفي",
    "أبو أحمد محمد بن حامد بن معمر بن عمران بن حسان بن سليمان بن قيس بن زياد بن عمرو بن المنذر الشامي",
    "سُلَيْمَانُ بْنُ زِيَادِ بنِ عبيد الله",
  ];

  it("lists what was typed as a phrase first: the whole name, a name starting with it, holding it, then the rest", () => {
    expect(filterBy(filterable(found, (x) => x), "سليمان بن زياد")).toEqual([
      "سليمان بن زياد",
      "سليمان بن زياد بن عبد الرحمن الثقفي",
      "سُلَيْمَانُ بْنُ زِيَادِ بنِ عبيد الله",
      "غوث بن سليمان بن زياد",
      // the words whole and apart, in the order typed
      "محمد بن يحيى بن سليمان بن زيد بن زياد",
      "أبو أحمد محمد بن حامد بن معمر بن عمران بن حسان بن سليمان بن قيس بن زياد بن عمرو بن المنذر الشامي",
      // the words whole in another order, each rank in the list's order
      "زياد بن سليم ، ويقال : ابن سليمان ، ويقال: ابن سلمى",
      "عبد الغفار بن داود بن مهران بن زياد بن رداد بن ربيعة بن سليمان بن عمير",
      "عبد الله بن الحكم بن أبي زياد : سليمان ، وقد ينسب إلى جده",
      "عبد الله بن زياد بن سليمان بن سمعان ، وقد ينسب إلى جده",
    ]);
    // a word found only inside another word comes last
    expect(filterBy(filterable(["سليمان بن زيادة", "زياد بن سليمان"], (x) => x), "سليمان زياد")).toEqual(["زياد بن سليمان", "سليمان بن زيادة"]);
  });

  it("ranks a phrase inside a word after the phrase whole, and keeps the list's order when asked", () => {
    const list = filterable(["حمادة بن علي", "علي بن حماد", "حماد بن زيد"], (x) => x);
    expect(filterBy(list, "حماد")).toEqual(["حماد بن زيد", "علي بن حماد", "حمادة بن علي"]);
    expect(filterBy(list, "حماد", { keepOrder: true })).toEqual(["حمادة بن علي", "علي بن حماد", "حماد بن زيد"]);
    // the words in the order typed, across a mark («زياد : سليمان»), before them in another order
    expect(filterBy(filterable(["ابن أبي زياد : سليمان", "سليمان أبو زياد"], (x) => x), "زياد سليمان")).toEqual(["ابن أبي زياد : سليمان", "سليمان أبو زياد"]);
    // an item's texts are lines: one of them whole is the best
    // of those found equally close, the heaviest first in a list that has weights; its own order when it is kept or empty
    const heavy = filterable(["علي أ", "علي ب", "بن علي"], (x) => x, (x) => (x === "علي ب" ? 9 : 0));
    expect(filterBy(heavy, "علي")).toEqual(["علي ب", "علي أ", "بن علي"]);
    expect(filterBy(heavy, "علي", { keepOrder: true })).toEqual(["علي أ", "علي ب", "بن علي"]);
    expect(filterBy(heavy, "")).toEqual(["علي أ", "علي ب", "بن علي"]);
    const two = filterable([{ a: "عمر بن علي", b: "x" }, { a: "y", b: "علي" }], (p) => [p.a, p.b]);
    expect(filterBy(two, "علي").map((p) => p.b)).toEqual(["علي", "x"]);
  });

  it("looks for a word of a text without what is joined to it, as the core does (filter.rs)", () => {
    expect(forms("الجَعْظَرِيُّ")).toEqual([["جعظري", false]]);
    expect(forms("والجواظ")).toEqual([["جواظ", false]]);
    expect(forms("للأعقاب")).toEqual([["أعقاب", false]]);
    expect(forms("الغر")).toEqual([["غر", true]]);
    expect(forms("فانتدب")).toEqual([["انتدب", true]]);
    expect(forms("قباء")).toEqual([["قبا", true]]);
    expect(forms("كساء")).toEqual([["ساء", true], ["كسا", true]]);
    expect(forms("بالدباء")).toEqual([["دباء", false], ["دبا", true]]);
    for (const none of ["ال", "بئر", "كيت", "جذعة", "ذو السويقتين", ""]) expect(forms(none)).toEqual([]);
    const list = filterable(["جعظري", "الجهاد", "جهاد", "دستور"], (x) => x);
    expect(filterNear(list, "الجعظري")).toEqual({ items: ["جعظري"], as: "جعظري" });
    expect(filterNear(list, "الجهاد")).toEqual({ items: ["الجهاد"], as: null });
    // a letter that may be the word's own is taken only for a whole word
    expect(filterNear(list, "بتور")).toEqual({ items: [], as: null });
  });
});
