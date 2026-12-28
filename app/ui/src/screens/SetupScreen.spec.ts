import { describe, expect, it } from "vitest";
import type { Schemas } from "../api";
import { byId, mountScreen } from "../test-helpers";
import SetupScreen from "./SetupScreen.vue";

const base: Schemas["Setup"] = { state: "building", needed: true, step: "indexes", done: 30, total: 60, error: null, room: null };

describe("SetupScreen", () => {
  it("marks the steps done, the current one and the progress", async () => {
    const w = await mountScreen(SetupScreen, { setup: base });
    expect(w.find(byId("setup-step-content")).classes()).toContain("done");
    expect(w.find(byId("setup-step-indexes")).classes()).toContain("now");
    expect(w.find(byId("setup-step-check")).classes()).not.toContain("done");
    expect(w.find(byId("setup-progress")).exists()).toBe(true);
  });

  it("shows why the build failed", async () => {
    const w = await mountScreen(SetupScreen, { setup: { ...base, state: "error", error: "check: table x" } });
    expect(w.find(byId("setup-error")).text()).toContain("check: table x");
    expect(w.find(byId("setup-progress")).exists()).toBe(false);
    // the step it stopped at is marked failed, not still turning
    expect(w.find(".pi-spin").exists()).toBe(false);
    expect(w.find(byId("setup-step-indexes")).find(".pi-times-circle").exists()).toBe(true);
  });

  it("offers to build again after a failure, and only then", async () => {
    const building = await mountScreen(SetupScreen, { setup: base });
    expect(building.find(byId("setup-retry")).exists()).toBe(false);
    const w = await mountScreen(SetupScreen, { setup: { ...base, state: "error", error: "io: No space left on device" } });
    expect(w.text()).toContain("نقص المساحة الخالية");
    await w.find(byId("setup-retry")).trigger("click");
    expect(w.emitted("retry")).toHaveLength(1);
  });

  it("says how much room is needed and how much there is, when the disk has too little", async () => {
    const setup: Schemas["Setup"] = {
      ...base, state: "error", step: null, done: 0, total: 0, error: "not enough free space: …", room: { needed: 1_528_102_497, free: 943_718_400 },
    };
    const w = await mountScreen(SetupScreen, { setup });
    expect(w.find(byId("setup-room")).text()).toBe("لا تكفي المساحة الخالية على القرص: يحتاج تجهيز المحتوى إلى 1.5 جيغابايت، والمتاح 900 ميغابايت.");
    // the numbers in place of the error's words and of the guess
    expect(w.find(byId("setup-error")).exists()).toBe(false);
    expect(w.text()).not.toContain("قد يكون السبب");
    await w.find(byId("setup-retry")).trigger("click");
    expect(w.emitted("retry")).toHaveLength(1);
  });
});
