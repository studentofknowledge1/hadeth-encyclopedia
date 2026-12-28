import { describe, expect, it } from "vitest";
import type { Schemas } from "./api";
import { trailText } from "./trail";

const trail = (over: Partial<Schemas["Trail"]> = {}): Schemas["Trail"] => ({
  version: "0.7.3",
  build: "r351.gbacfeda",
  integrity: { state: "ok", source_sha256: "98c7ab", checked_at: "2026-12-22T10:00:00Z", error: null },
  calls: [
    { method: "GET", path: "/v1/books/1", body: null },
    { method: "POST", path: "/v1/search", body: '{"mode":"root","combine":"any","text":"الصلاة"}' },
  ],
  ...over,
});

const seen = { path: "/node/7", title: "صحيح البخاري ٣", section: "الشرح" };

describe("trailText", () => {
  it("writes the trail as lines to paste in a report: the build, the data's record, each call to make again", () => {
    expect(trailText(trail(), seen)).toBe(
      [
        "talib-hadith 0.7.3.r351.gbacfeda",
        "data: source sha256 98c7ab (ok, checked 2026-12-22T10:00:00Z)",
        "page: #/node/7 «صحيح البخاري ٣», الشرح",
        "calls (2, oldest first):",
        "GET /v1/books/1",
        'POST /v1/search {"mode":"root","combine":"any","text":"الصلاة"}',
      ].join("\n"),
    );
  });

  it("says when the build and the data's record are not known, and when no call was made", () => {
    expect(trailText(trail({ build: null, integrity: null, calls: [] }), { ...seen, section: null })).toBe(
      ["talib-hadith 0.7.3", "data: no record (the content given directly)", "page: #/node/7 «صحيح البخاري ٣»", "calls (0, oldest first):"].join("\n"),
    );
  });
});
