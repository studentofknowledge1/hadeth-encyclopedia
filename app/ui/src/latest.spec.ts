import { describe, expect, it } from "vitest";
import { latest } from "./latest";

describe("latest", () => {
  it("keeps only the ticket taken last valid, for each loader apart", () => {
    const loads = latest();
    const other = latest();
    const first = loads();
    const kept = other();
    expect(first()).toBe(true);
    const second = loads();
    expect(first()).toBe(false);
    expect(second()).toBe(true);
    expect(kept()).toBe(true);
  });

  it("peeks at the latest ticket without making the others stale", () => {
    const loads = latest();
    const running = loads();
    const step = loads.peek();
    expect(running()).toBe(true);
    expect(step()).toBe(true);
    loads();
    expect(step()).toBe(false);
  });
});
