import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Schemas } from "./api";

/** What GET /v1/status answers; every other GET an empty list. */
const status = vi.fn();
vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  get: (path: string) => (path === "/v1/status" ? status() : Promise.resolve([])),
  post: () => Promise.resolve({}),
}));

const notNeeded: Schemas["Setup"] = { state: "idle", needed: false, step: null, done: 0, total: 0, error: null, room: null };
const closed: Schemas["Status"] = { version: "1", build: null, content: false, search: false, user: true, search_pending: false, search_error: null, user_error: null, user_newer: false, setup: notNeeded, integrity: null };

async function mountApp() {
  vi.resetModules();
  const { default: App } = await import("./App.vue");
  // in the page: the work in it is heard by the window (work.ts)
  const w = mount(App, { attachTo: document.body });
  await flushPromises();
  return w;
}

describe("App", () => {
  beforeEach(() => {
    window.location.hash = "#/books";
    status.mockReset();
  });

  it("renders the root element used by the E2E suites", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    const w = await mountApp();
    expect(w.find('[data-robotframework-id="app-shell-root"]').exists()).toBe(true);
    expect(w.find('[data-robotframework-id="app-no-content"]').exists()).toBe(false);
  });

  it("welcomes the reader when no content ships with it and none was built", async () => {
    status.mockResolvedValue(closed);
    const w = await mountApp();
    expect(w.find('[data-robotframework-id="app-no-content"]').exists()).toBe(true);
    expect(w.get('[data-robotframework-id="greeting"]').text()).toBe("السلام عليكم ورحمة الله");
    expect(w.get('[data-robotframework-id="greeting-app"]').text()).toBe("موسوعة طالب الحديث");
  });

  it("shows the Setup screen while the first start builds the data", async () => {
    status
      .mockResolvedValueOnce({ ...closed, setup: { ...notNeeded, needed: true } })
      .mockResolvedValue({ ...closed, setup: { ...notNeeded, needed: true, state: "building", step: "content", total: 3 } });
    const w = await mountApp();
    await vi.waitFor(() => expect(w.find('[data-robotframework-id="setup-screen"]').exists()).toBe(true));
    expect(w.find('[data-robotframework-id="app-no-content"]').exists()).toBe(false);
    // nothing is open yet: the bar of the tabs stood in the middle of the page, under the screen's card
    expect(w.find('[data-robotframework-id="tabs"]').exists()).toBe(false);
  });

  it("comes back to a place whose text is late, unless the person has moved the page meanwhile", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    for (const moves of [false, true]) {
      const w = await mountApp();
      const { open, show, scroller } = await import("./router");
      const { tabs, keepScroll } = await import("./tabs");
      const el = scroller.el;
      if (el === null) throw new Error("no content");
      // as the window does it: no further down than what there is
      let [at, end] = [0, 0];
      Object.defineProperty(el, "scrollTop", { get: () => at, set: (top: number) => (at = Math.min(top, end)) });
      const first = tabs.active;
      open("/narrators");
      await flushPromises();
      const left = tabs.list.find((t) => t.id === first);
      if (left) left.scroll[left.at] = 1100;
      show(first);
      await flushPromises();
      // two seconds go by with nothing drawn, then the text comes
      const now = Date.now();
      const clock = vi.spyOn(Date, "now").mockReturnValue(now + 2000);
      if (moves) window.dispatchEvent(new Event("wheel"));
      await new Promise((next) => setTimeout(next, 50));
      end = 5000;
      await new Promise((next) => setTimeout(next, 100));
      expect(at).toBe(moves ? 0 : 1100);
      clock.mockRestore();
      keepScroll(0);
      w.unmount();
    }
  });

  it("closes the tab shown by Ctrl+W, goes along the tabs by Ctrl+Tab and steps back by Alt+→", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    const w = await mountApp();
    const { open, go } = await import("./router");
    const { tabs, activePath } = await import("./tabs");
    const press = async (key: string, mods: KeyboardEventInit = {}): Promise<void> => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key, cancelable: true, ...mods }));
      await flushPromises();
    };
    open("/narrators");
    open("/takhreej");
    await flushPromises();
    expect(tabs.list).toHaveLength(3);
    await press("w", { ctrlKey: true });
    expect(tabs.list).toHaveLength(2);
    expect(activePath()).toBe("/narrators");
    await press("Tab", { ctrlKey: true });
    expect(tabs.active).toBe(tabs.list[0]?.id);
    await press("Tab", { ctrlKey: true, shiftKey: true });
    expect(activePath()).toBe("/narrators");
    // the first tab is never closed
    await press("PageUp", { ctrlKey: true });
    await press("w", { ctrlKey: true });
    expect(tabs.list).toHaveLength(2);
    go("/statistics");
    await flushPromises();
    await press("ArrowRight", { altKey: true });
    expect(activePath()).toBe("/books");
    await press("ArrowLeft", { altKey: true });
    expect(activePath()).toBe("/statistics");
    expect(w.find('[data-robotframework-id="top-back"]').attributes("title")).toBe("رجوع (Alt+→)");
  });
  it("steps back and forward in the tab by the mouse's side buttons, once, the webview's own step undone", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    await mountApp();
    const { go } = await import("./router");
    const { activePath } = await import("./tabs");
    const mouse = async (type: string, button: number): Promise<MouseEvent> => {
      const e = new MouseEvent(type, { button, cancelable: true });
      window.dispatchEvent(e);
      await flushPromises();
      return e;
    };
    go("/statistics");
    go("/takhreej");
    await flushPromises();
    // the press is taken from the webview, the step is made when the button is let go
    expect((await mouse("mousedown", 3)).defaultPrevented).toBe(true);
    expect(activePath()).toBe("/takhreej");
    await mouse("mouseup", 3);
    expect(activePath()).toBe("/statistics");
    // WebKitGTK's step in its own history, which follows: not another step; the address names the tab's place again
    window.location.hash = "#/books";
    window.dispatchEvent(new HashChangeEvent("hashchange"));
    await flushPromises();
    expect(activePath()).toBe("/statistics");
    expect(window.location.hash).toBe("#/statistics");
    // once: an address set next is a step again
    window.location.hash = "#/books";
    window.dispatchEvent(new HashChangeEvent("hashchange"));
    await flushPromises();
    expect(activePath()).toBe("/books");
    go("/takhreej");
    await mouse("mouseup", 3);
    expect(activePath()).toBe("/books");
    await mouse("mouseup", 4);
    expect(activePath()).toBe("/takhreej");
    await new Promise((r) => setTimeout(r, 600));
    // the other buttons are not steps
    expect((await mouse("mouseup", 1)).defaultPrevented).toBe(false);
    expect(activePath()).toBe("/takhreej");
  });

  it("keeps the side menu open while the person goes along its sections, and folds it once they work in the page", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    localStorage.removeItem("talib.prefs");
    // the app with its preferences kept, as main.ts starts it
    const started = async () => {
      const app = await mountApp();
      (await import("./prefs")).startPrefs();
      return app;
    };
    let w = await started();
    const shell = () => w.get('[data-robotframework-id="app-shell-root"]');
    const toggle = () => w.get('[data-robotframework-id="nav-toggle"]');
    const settled = async () => {
      await new Promise((done) => setTimeout(done, 0));
      await flushPromises();
    };
    const work = async () => {
      await w.get('[data-robotframework-id="top-theme"]').trigger("click");
      await settled();
    };
    // at the start: open, the names shown
    expect(shell().classes()).not.toContain("rail");
    expect(toggle().attributes("aria-expanded")).toBe("true");
    // its sections, and what they open by themselves: open still
    for (const name of ["search", "statistics", "narrators"]) {
      await w.get(`[data-robotframework-id="nav-${name}"]`).trigger("click");
      await settled();
      expect(shell().classes()).not.toContain("rail");
    }
    // work in the page: folded, each entry named by its title
    await work();
    expect(shell().classes()).toContain("rail");
    expect(w.get('[data-robotframework-id="nav-search"]').attributes("title")).toBe("بحث نصي");
    expect(toggle().attributes("aria-expanded")).toBe("false");
    // opened by its toggle: open for a look and its sections, folded again by the next work
    await toggle().trigger("click");
    await w.get('[data-robotframework-id="nav-books"]').trigger("click");
    await settled();
    expect(shell().classes()).not.toContain("rail");
    await work();
    expect(shell().classes()).toContain("rail");
    await toggle().trigger("click");
    w.unmount();
    // the next start: open, and folded by the work
    w = await started();
    expect(shell().classes()).not.toContain("rail");
    await work();
    expect(shell().classes()).toContain("rail");
    w.unmount();
    // an "open" kept by the version before is the automatic menu
    localStorage.setItem("talib.prefs", JSON.stringify({ nav: "open" }));
    w = await started();
    expect(shell().classes()).not.toContain("rail");
    await work();
    expect(shell().classes()).toContain("rail");
    w.unmount();
    localStorage.removeItem("talib.prefs");
    w = await started();
    // folded by its toggle: folded from the next start on, and its sections do not open it
    await toggle().trigger("click");
    w.unmount();
    w = await started();
    await w.get('[data-robotframework-id="nav-books"]').trigger("click");
    await settled();
    expect(shell().classes()).toContain("rail");
    w.unmount();
    localStorage.removeItem("talib.prefs");
  });

  it("folds the side menu by a shortcut that goes to the search or along the tabs, not by one that sizes the interface", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    localStorage.removeItem("talib.prefs");
    const w = await mountApp();
    const rail = () => w.get('[data-robotframework-id="app-shell-root"]').classes().includes("rail");
    const press = async (key: string): Promise<void> => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key, ctrlKey: true, cancelable: true }));
      await new Promise((done) => setTimeout(done, 0));
      await flushPromises();
    };
    await press("0");
    expect(rail()).toBe(false);
    await press("k");
    expect(rail()).toBe(true);
    w.unmount();
  });

  it("folds and unfolds the side menu by the toggle in its header and by Ctrl+B, named in the toggle's title", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    localStorage.removeItem("talib.prefs");
    const w = await mountApp();
    const shell = () => w.get('[data-robotframework-id="app-shell-root"]');
    const toggle = w.get('.side .brand [data-robotframework-id="nav-toggle"]');
    expect(toggle.attributes("title")).toContain("Ctrl+B");
    const press = async (): Promise<boolean> => {
      const kept = window.dispatchEvent(new KeyboardEvent("keydown", { key: "b", ctrlKey: true, cancelable: true }));
      await flushPromises();
      return kept;
    };
    expect(await press()).toBe(false);
    expect(shell().classes()).toContain("rail");
    expect(toggle.attributes("title")).toContain("Ctrl+B");
    await press();
    expect(shell().classes()).not.toContain("rail");
    await toggle.trigger("click");
    expect(shell().classes()).toContain("rail");
    w.unmount();
  });

  it("offers «بلّغ عن مشكلة» on every page, for the page shown", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    const w = await mountApp();
    const { go, open } = await import("./router");
    for (const [to, name] of [["/statistics", "إحصائيات"], ["/settings", "الإعدادات"], ["/books", "كتب المتون"]] as const) {
      (to === "/settings" ? open : go)(to);
      await flushPromises();
      const button = w.get('header [data-robotframework-id="top-report"]');
      expect([button.text(), button.attributes("title")]).toEqual(["بلّغ عن مشكلة", "بلّغ عن مشكلة في هذه الصفحة"]);
      await button.trigger("click");
      expect(w.get('[data-robotframework-id="report-page"]').text()).toContain(name);
      await w.get('dialog [aria-label="إغلاق"]').trigger("click");
    }
    w.unmount();
  });

  describe("«التحقق من التحديثات»", () => {
    const fetched = vi.fn();
    const newer = () => new Response(JSON.stringify([{ tag_name: "v1.0.1", published_at: "2026-12-28T12:00:00Z", body: "" }]));
    const open = { ...closed, version: "1.0.0", content: true };
    const dialog = (w: Awaited<ReturnType<typeof mountApp>>) => w.find('[data-robotframework-id="update"]');
    beforeEach(() => {
      vi.stubGlobal("fetch", fetched.mockReset().mockImplementation(() => Promise.resolve(newer())));
      localStorage.removeItem("talib.updateAsked");
    });
    afterEach(() => {
      vi.unstubAllGlobals();
      localStorage.setItem("talib.updateAsked", "1");
    });

    it("is asked by its button alone once the first start has asked", async () => {
      localStorage.setItem("talib.updateAsked", "1");
      status.mockResolvedValue(open);
      const w = await mountApp();
      expect(fetched).not.toHaveBeenCalled();
      expect(dialog(w).exists()).toBe(false);
      await w.get('header [data-robotframework-id="top-update"]').trigger("click");
      await vi.waitFor(() => expect(w.find('[data-robotframework-id="update-newer"]').exists()).toBe(true));
      expect(fetched).toHaveBeenCalledOnce();
      w.unmount();
    });

    it("is asked by the first start after its preparation, and shown when there is a newer version, once", async () => {
      let ready = false;
      status.mockImplementation(() => Promise.resolve(ready ? { ...open, setup: { ...notNeeded, state: "done" } } : { ...closed, setup: { ...notNeeded, needed: true, state: "building" } }));
      let w = await mountApp();
      await vi.waitFor(() => expect(w.find('[data-robotframework-id="setup-screen"]').exists()).toBe(true));
      expect(fetched).not.toHaveBeenCalled();
      ready = true;
      await vi.waitFor(() => expect(dialog(w).exists()).toBe(true));
      expect(w.find('[data-robotframework-id="setup-screen"]').exists()).toBe(false);
      await w.get('[data-robotframework-id="update-dialog"] [aria-label="إغلاق"]').trigger("click");
      expect(dialog(w).exists()).toBe(false);
      w.unmount();
      w = await mountApp();
      await new Promise((next) => setTimeout(next, 20));
      expect(dialog(w).exists()).toBe(false);
      expect(fetched).toHaveBeenCalledOnce();
      w.unmount();
    });

    it("waits for the data being prepared again when that began meanwhile", async () => {
      let answer: (r: Response) => void = () => undefined;
      fetched.mockImplementation(() => new Promise((done) => (answer = done)));
      status.mockResolvedValue(open);
      const w = await mountApp();
      const { app } = await import("./store");
      app.setup = { ...notNeeded, state: "building" };
      await flushPromises();
      answer(newer());
      await new Promise((next) => setTimeout(next, 20));
      expect(dialog(w).exists()).toBe(false);
      app.setup = null;
      await vi.waitFor(() => expect(dialog(w).exists()).toBe(true));
      w.unmount();
    });

    it("says nothing by itself when this is the latest version or the check fails", async () => {
      status.mockResolvedValue(open);
      for (const answer of [() => Promise.resolve(new Response('[{"tag_name":"v1.0.0"}]')), () => Promise.reject(new TypeError("Load failed"))]) {
        localStorage.removeItem("talib.updateAsked");
        fetched.mockImplementation(answer);
        const w = await mountApp();
        await vi.waitFor(() => expect(localStorage.getItem("talib.updateAsked")).toBe("1"));
        await new Promise((next) => setTimeout(next, 20));
        expect(dialog(w).exists()).toBe(false);
        expect(w.find('[role="alert"]').exists()).toBe(false);
        w.unmount();
      }
      expect(fetched).toHaveBeenCalledTimes(2);
    });
  });

  it("sizes the interface by Ctrl+=, Ctrl+- and Ctrl+0", async () => {
    status.mockResolvedValue({ ...closed, content: true });
    // last of the file: an App left mounted keeps its window listeners
    await mountApp();
    const { prefs } = await import("./prefs");
    prefs.uiScale = 100;
    const press = (key: string): boolean => window.dispatchEvent(new KeyboardEvent("keydown", { key, ctrlKey: true, cancelable: true }));
    expect(press("=")).toBe(false);
    expect(prefs.uiScale).toBe(110);
    press("=");
    press("-");
    press("-");
    press("-");
    expect(prefs.uiScale).toBe(90);
    press("0");
    expect(prefs.uiScale).toBe(100);
  });
});
