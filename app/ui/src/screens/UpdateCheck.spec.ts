import { mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { app } from "../store";
import { update, type Release } from "../update";
import UpdateCheck from "./UpdateCheck.vue";

const again = vi.hoisted(() => vi.fn());
vi.mock("../update", async (original) => ({ ...(await original<typeof import("../update")>()), checkForUpdates: again }));

const byId = (id: string) => `[data-robotframework-id="${id}"]`;
const shown = (state: typeof update.state, newer: Release[] = []) => {
  Object.assign(update, { state, newer });
  return mount(UpdateCheck);
};

describe("the dialog of the updates", () => {
  beforeEach(() => (app.status.version = "1.0.0"));

  it("says it is checking, and offers nothing yet", () => {
    const w = shown("checking");
    expect(w.text()).toBe("جارٍ التحقق…");
    expect(w.findAll("a, button")).toHaveLength(0);
  });

  it("says that this is the latest version", () => {
    const w = shown("latest");
    expect(w.text()).toBe("لديك أحدث إصدار: 1.0.0");
    expect(w.findAll("a, button")).toHaveLength(0);
  });

  it("shows the changes of every newer version, as text, and where to download", () => {
    const w = shown("newer", [
      { version: "1.0.2", day: "2026-12-30T12:00:00Z", changes: [{ kind: "heading", text: "البحث" }, { kind: "list", items: ["<img src=x onerror=alert(1)>", "أوضح"] }] },
      { version: "1.0.1", day: null, changes: [{ kind: "text", text: "إصلاحات" }] },
    ]);
    expect(w.find(byId("update-newer")).text()).toBe("صدر الإصدار 1.0.2 يوم 30 ديسمبر 2026، وإصدارك 1.0.0.");
    expect(w.findAll("h4").map((h) => h.text())).toEqual(["الجديد في الإصدار 1.0.2", "الجديد في الإصدار 1.0.1"]);
    expect(w.findAll("li").map((l) => l.text())).toEqual(["<img src=x onerror=alert(1)>", "أوضح"]);
    expect(w.find("img").exists()).toBe(false);
    expect(w.find(byId("update-download")).attributes("href")).toBe("https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest");
  });

  it("offers the download of a version that says nothing of its changes", () => {
    const w = shown("newer", [{ version: "1.0.1", day: null, changes: [] }]);
    expect(w.find(byId("update-newer")).text()).toBe("صدر الإصدار 1.0.1، وإصدارك 1.0.0.");
    expect(w.find(byId("update-changes")).exists()).toBe(false);
    expect(w.find(byId("update-download")).exists()).toBe(true);
  });

  it("says that it failed, never «up to date», and checks again", async () => {
    const w = shown("failed");
    expect(w.text()).toContain("تعذّر التحقق من التحديثات");
    expect(w.text()).not.toContain("أحدث إصدار");
    await w.find(byId("update-again")).trigger("click");
    expect(again).toHaveBeenCalledOnce();
    expect(w.find(byId("update-download")).text()).toBe("فتح صفحة التنزيل");
  });
});
