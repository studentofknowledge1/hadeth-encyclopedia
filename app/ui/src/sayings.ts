// The critics' sayings on a narrator as «أقوال العلماء» and «تصنيفات خاصة» show them: the critic's heading, the mark
// after a name the program found; a saying's references are ReferenceLinks (screens/ReferenceLink.vue).
import type { Schemas } from "./api";

export type CriticGroup = Schemas["CriticGroup"];
export type ShownSaying = Schemas["ShownSaying"];

/** A run of one critic's sayings, drawn under his heading. */
export interface CriticRun { key: string; group: CriticGroup; sayings: readonly ShownSaying[] }

/** A critic's heading: his name, the names of a saying's critics together, or «قائل غير معيَّن». */
export const criticName = (g: CriticGroup): string => (g.names.length > 0 ? g.names.join("، ") : "قائل غير معيَّن");

/** What the mark after a name the program found says. */
export const INFERRED_TITLE: Record<NonNullable<CriticGroup["inferred"]>, string> = {
  book: "لا تسمّي البيانات قائل هذا القول؛ نسبه البرنامج إلى مؤلف الكتاب الذي نُقل منه.",
  text: "لا تسمّي البيانات قائل هذا القول؛ نسبه البرنامج إلى من سمّاه النص.",
};

/** A saying's key in a list: its say ids. */
export const sayingKey = (s: ShownSaying): string => s.say_ids.join("-");

