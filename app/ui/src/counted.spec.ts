import { expect, it } from "vitest";
import { counted, countedParts, RESULTS } from "./counted";

it("says a count with its noun as Arabic does", () => {
  const noun = ["موضع واحد", "موضعين", "مواضع", "موضعًا", "موضع"] as const;
  expect([1, 2, 3, 10, 11, 54, 100, 103, 674].map((n) => counted(n, noun))).toEqual([
    "موضع واحد", "موضعين", "3 مواضع", "10 مواضع", "11 موضعًا", "54 موضعًا", "100 موضع", "103 مواضع", "674 موضعًا",
  ]);
});

it("gives the count apart from its noun, for a list that draws it so", () => {
  expect([1, 2, 3, 11, 100, 102, 246, 2063].map((n) => countedParts(n, RESULTS))).toEqual([
    ["نتيجة واحدة", ""], ["نتيجتان", ""], ["3", "نتائج"], ["11", "نتيجة"], ["100", "نتيجة"], ["102", "نتيجة"], ["246", "نتيجة"], ["2,063", "نتيجة"],
  ]);
});
