// The app's screens as the side list names them, and the name of a tab before its screen names its place.
import { ar } from "./prefs";
import type { Route } from "./router";

export const SCREENS = [
  { name: "books", label: "كتب المتون", icon: "pi-book" },
  { name: "search", label: "بحث نصي", icon: "pi-search" },
  { name: "subjects", label: "المواضيع", icon: "pi-tags" },
  { name: "narrators", label: "قائمة الرواة", icon: "pi-users" },
  { name: "takhreej", label: "التخريج", icon: "pi-sitemap" },
  { name: "compare", label: "مقارنة المصنفات", icon: "pi-clone" },
  { name: "reference", label: "المعاجم والفهارس", icon: "pi-compass" },
  { name: "scholars", label: "أقوال العلماء", icon: "pi-verified" },
  { name: "statistics", label: "إحصائيات", icon: "pi-chart-bar" },
  { name: "comments", label: "التعليقات والمجالات", icon: "pi-comments" },
  { name: "settings", label: "الإعدادات", icon: "pi-cog" },
] as const;

/** The side list's entry a route belongs to (the viewer and a narrator's page sit under their lists). */
export function sectionOf(name: string): string {
  return name === "book" || name === "node" || name === "chains" ? "books" : name === "narrator" ? "narrators" : name;
}

/** A tab's name from its route alone. */
export function routeTitle(r: Route): string {
  if (r.name === "search" && r.params[0]) return `بحث: ${r.params[0]}`;
  if (r.name === "chains") return "شجرة الأسانيد";
  if (r.name === "narrator") return "راوٍ";
  const s = SCREENS.find((x) => x.name === sectionOf(r.name));
  return s?.label ?? SCREENS[0].label;
}

export const iconOf = (r: Route): string => SCREENS.find((x) => x.name === sectionOf(r.name))?.icon ?? "pi-book";

/** A text's name in its tab: its book, and its hadith number when it has one. */
export function hadithName(n: { book_title?: string | null; hadith?: { numbering_print1?: string | null } | null }): string {
  const number = n.hadith?.numbering_print1?.trim();
  return [n.book_title ?? "", number ? ar(number) : ""].filter(Boolean).join(" ");
}
