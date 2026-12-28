import { nextTick } from "vue";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { goIn, resetTabs, step } from "./tabs";
import { keptFilter, useOpened } from "./listState";

describe("listState", () => {
  beforeEach(() => resetTabs("/reference/indexes"));

  it("keeps a list's filter in the tab's step, and brings the list's top back when it is emptied", async () => {
    const restart = vi.fn();
    const filter = keptFilter("reference.filter", { restart });
    filter.value = "أبا";
    await nextTick();
    expect(restart).not.toHaveBeenCalled();
    expect(keptFilter("reference.filter").value).toBe("أبا");
    filter.value = "  ";
    await nextTick();
    await nextTick();
    expect(restart).toHaveBeenCalledTimes(1);
    // carried to a step opened from the list in the same tab, and found again by Back
    const carried = keptFilter("narrators.filter", { carry: true });
    carried.value = "سليمان";
    goIn("/narrator/5");
    expect(keptFilter("narrators.filter", { carry: true }).value).toBe("سليمان");
    step(-1);
    expect(keptFilter("narrators.filter", { carry: true }).value).toBe("سليمان");
  });

  it("marks the item opened last, kept in the tab's step", () => {
    const opened = useOpened<string>("scholars.opened");
    expect(opened.is("/node/5")).toBe(false);
    opened.note("/node/5");
    const again = useOpened<string>("scholars.opened");
    expect(again.is("/node/5")).toBe(true);
    expect(again.is("/node/6")).toBe(false);
    expect(again.is(null)).toBe(false);
    goIn("/scholars/sayings");
    expect(useOpened<string>("scholars.opened").last.value).toBeNull();
  });
});
