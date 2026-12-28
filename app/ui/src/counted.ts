// A count with its noun, as Arabic says it: «رواية واحدة», «روايتان», «٣ روايات», «٥٤ رواية».
import { num } from "./prefs";

/** One, two, three to ten, eleven to ninety-nine, and what follows a hundred («١٠٠ موضع»; as the fourth when not given). */
export type Noun = readonly [one: string, two: string, few: string, many: string, hundred?: string];

export function counted(n: number, noun: Noun): string {
  return countedParts(n, noun).join(" ").trim();
}

/** The same in two, the count drawn apart from its noun: «٣» and «نتائج». The word that holds both is the count:
 *  «نتيجتان», and nothing after it. */
export function countedParts(n: number, [one, two, few, many, hundred = many]: Noun): [count: string, noun: string] {
  if (n === 1) return [one, ""];
  if (n === 2) return [two, ""];
  const rest = n % 100;
  return [num(n), rest >= 3 && rest <= 10 ? few : rest > 10 ? many : hundred];
}

/** What a search found, as every search of the app says it. */
export const RESULTS: Noun = ["نتيجة واحدة", "نتيجتان", "نتائج", "نتيجة"];
/** Texts of the books, as a list of them and a topic say how many. */
export const TEXTS: Noun = ["نص واحد", "نصّان", "نصوص", "نصًّا", "نص"];
export const NO_RESULTS = "لا نتائج";
