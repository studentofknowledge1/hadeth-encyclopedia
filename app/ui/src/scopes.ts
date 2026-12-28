// The user's saved scopes (مجال العرض: «مجالات المستخدم») as the screens use them: the books a scope limits a list to;
// and the places بحث نصي offers, the two Sahihs and the six books before the user's own (SearchBooks.vue).
import type { Schemas } from "./api";

/** The books of a saved scope (those made on the comments screen list their books; others have none to use). */
export function booksOf(s: Schemas["UserScope"] | undefined): number[] | null {
  if (s === undefined) return null;
  try {
    const ids = (JSON.parse(s.definition) as { books?: number[] }).books ?? [];
    return ids.length > 0 ? ids : null;
  } catch {
    return null;
  }
}

/** The scopes that limit to some books: the ones a screen offers. */
export const usableScopes = (all: readonly Schemas["UserScope"][]): Schemas["UserScope"][] => all.filter((s) => booksOf(s) !== null);

/** A place chosen in بحث نصي: a scope of the user's by its id, or one the app has by itself. */
export type ScopeId = number | "sahihs" | "six";

/** Some books searched together: the name in the list, and as the button says it («في الصحيحين»). */
export interface SearchPlace {
  id: ScopeId;
  name: string;
  in: string;
  books: number[];
}

const OWN: readonly SearchPlace[] = [
  { id: "sahihs", name: "الصحيحان", in: "في الصحيحين", books: [1, 2] },
  { id: "six", name: "الكتب الستة", in: "في الكتب الستة", books: [1, 2, 3, 4, 5, 6] },
];

/** A scope as it is kept, null when it is none of these. */
export const scopeId = (v: unknown): ScopeId | null => (typeof v === "number" || OWN.some((p) => p.id === v) ? (v as ScopeId) : null);

/** The places offered: the app's, then the user's. One the user has made under the same name stands for the app's
 *  (unless that is the one chosen). */
export function searchPlaces(scopes: readonly Schemas["UserScope"][], chosen: ScopeId | null): SearchPlace[] {
  const users = usableScopes(scopes);
  const own = OWN.filter((p) => p.id === chosen || !users.some((s) => s.name.trim() === p.name));
  return [...own, ...users.map((s) => ({ id: s.id, name: s.name, in: `في «${s.name}»`, books: booksOf(s) ?? [] }))];
}
