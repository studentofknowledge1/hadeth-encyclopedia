// «بلّغ عن مشكلة» (screens/ReportProblem.vue): the trail of the last content calls (GET /v1/trail, talib-api's routes/trail.rs) as
// text to paste into a report. Each call a line to make again: «GET <path>», or «POST <path> <its JSON body>»; above
// them the version with its build and the data's record, which a replay must have the same, and the page seen. In English and the
// Latin digits: a report goes to whoever reproduces it, with the API's own names.
import type { Schemas } from "./api";

/** The page the report is about: its place, its name, and the section read in it. */
export interface Seen {
  path: string;
  title: string;
  section: string | null;
}

/** The trail's text, ready to paste into a report. */
export function trailText(t: Schemas["Trail"], seen: Seen): string {
  const data = t.integrity
    ? `data: source sha256 ${t.integrity.source_sha256} (${t.integrity.state}${t.integrity.checked_at ? `, checked ${t.integrity.checked_at}` : ""})`
    : "data: no record (the content given directly)";
  const calls = t.calls.map((c) => (c.body === null ? `${c.method} ${c.path}` : `${c.method} ${c.path} ${c.body}`));
  const page = `page: #${seen.path} «${seen.title}»${seen.section ? `, ${seen.section}` : ""}`;
  return [`talib-hadith ${[t.version, t.build].filter(Boolean).join(".")}`, data, page, `calls (${t.calls.length}, oldest first):`, ...calls].join("\n");
}
