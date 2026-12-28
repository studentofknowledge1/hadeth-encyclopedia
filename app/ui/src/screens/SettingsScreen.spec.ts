import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, type Schemas } from "../api";
import { FONTS } from "../fonts";
import { prefs } from "../prefs";
import { app, NOTHING_OPEN } from "../store";
import { goIn } from "../tabs";
import { byId, mountScreen } from "../test-helpers";
import SettingsScreen from "./SettingsScreen.vue";

const get = vi.fn();
const post = vi.fn();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (...a: unknown[]) => get(...a),
  post: (...a: unknown[]) => post(...a),
}));
const openOutside = vi.fn();
vi.mock("../outside", async (original) => ({ ...(await original<typeof import("../outside")>()), openOutside: (a: string) => openOutside(a) }));

const settings = (enabled: boolean, port: number, running = enabled): Schemas["Settings"] => ({ loopback: { enabled, port, running } });

/** What the loopback server is said to do, and what its button does. */
const state = (w: Awaited<ReturnType<typeof mountScreen>>): string[] =>
  ["settings-loopback-state", "settings-loopback-turn"].map((id) => w.find(byId(id)).text());

describe("SettingsScreen", () => {
  beforeEach(() => {
    get.mockReset();
    post.mockReset();
    get.mockResolvedValue(settings(false, 28462));
    app.error = "";
  });

  it("sizes the interface apart from the hadith's text, its keys said in its title", async () => {
    prefs.uiScale = 100;
    prefs.textSize = 28;
    const w = await mountScreen(SettingsScreen);
    const size = w.find(byId("settings-ui-size"));
    expect(size.attributes("title")).toBe("أكبر: Ctrl+=، أصغر: Ctrl+-، الحجم المعتاد: Ctrl+0");
    await size.setValue("130");
    expect(prefs.uiScale).toBe(130);
    expect(prefs.textSize).toBe(28);
    expect(w.find(byId("settings-ui-size-value")).text()).toBe("130٪");
    await w.find(byId("settings-ui-size-normal")).trigger("click");
    expect(prefs.uiScale).toBe(100);
    expect(w.find(byId("settings-ui-size-normal")).attributes("disabled")).toBeDefined();
  });

  it("names the version and the build it is, in «عن البرنامج»", async () => {
    app.status = { ...NOTHING_OPEN, content: true, version: "0.7.3", build: "r351.gbacfeda" };
    const w = await mountScreen(SettingsScreen);
    expect(w.find(byId("settings-version")).text()).toBe("الإصدار 0.7.3.r351.gbacfeda");
    app.status = { ...NOTHING_OPEN, content: true, version: "0.7.3", build: null };
    await flushPromises();
    expect(w.find(byId("settings-version")).text()).toBe("الإصدار 0.7.3");
  });

  it("says what the app is, its known faults, its licence and its version, in «عن البرنامج»", async () => {
    app.status = { ...NOTHING_OPEN, content: true, version: "1.0.0", build: null };
    const w = await mountScreen(SettingsScreen);
    const said = w.findAll(`${byId("settings-about")} > p`).map((p) => p.text());
    expect(said).toHaveLength(5);
    expect(said[0]).toBe("موسوعة طالب الحديث برنامج لدراسة الحديث وعلومه.");
    expect(said[1]).toMatch(/^في البيانات أخطاء معروفة/);
    expect(said[2]).toBe("برنامج حر برخصة GPL-3.0");
    expect(said[3]).toBe("الإصدار 1.0.0");
    expect(said[4]).toBe("للتواصل مع المطوّر: iresearch@tutanota.com");
  });

  it("links the page of the reports and the developer's mail, their addresses still text to read and select", async () => {
    const w = await mountScreen(SettingsScreen);
    document.body.append(w.element);
    const issues = "https://github.com/studentofknowledge1/hadeth-encyclopedia/issues";
    expect(w.find(byId("settings-report-open")).attributes("href")).toBe(issues);
    expect(w.find(byId("settings-report-address")).text()).toBe(issues);
    // opened by the program outside its window: nothing asks for a window of the web view's own
    expect(w.findAll("a[target]")).toHaveLength(0);
    // the mail once on the screen: in «عن البرنامج», the report's place for it being the dialog
    expect(w.find(byId("settings-report-developer")).exists()).toBe(false);
    const mail = w.find(`${byId("settings-developer")} a`);
    expect(mail.text()).toBe("iresearch@tutanota.com");
    await mail.trigger("click");
    await mail.trigger("keydown", { key: "Enter" });
    expect(openOutside.mock.calls).toEqual([["mailto:iresearch@tutanota.com"], ["mailto:iresearch@tutanota.com"]]);
    // the end of a selection of the address is no click on it
    window.getSelection()?.selectAllChildren(mail.element);
    await mail.trigger("click");
    expect(openOutside).toHaveBeenCalledTimes(2);
    window.getSelection()?.removeAllRanges();
    w.unmount();
  });

  it("tells the reader's shortcuts and the licences of the fonts and icons unfolded, one part at a time", async () => {
    const w = await mountScreen(SettingsScreen);
    expect(w.find(byId("settings-about-keys-list")).exists()).toBe(false);
    await w.find(byId("settings-about-keys")).trigger("click");
    expect(w.findAll(`${byId("settings-about-keys-list")} li`)[0]?.text()).toBe("← →الحديث التالي، والسابق");
    await w.find(byId("settings-about-fonts")).trigger("click");
    expect(w.find(byId("settings-about-keys-list")).exists()).toBe(false);
    expect(w.findAll(`${byId("settings-about-fonts-list")} li`)).toHaveLength(FONTS.length + 1);
    expect(w.find(byId("settings-about-icons")).text()).toMatch(/PrimeIcons 7.*MIT$/);
  });

  it("offers the trail of a problem report, copied as text, and says what it holds and that nothing of the person's is in it", async () => {
    const t: Schemas["Trail"] = { version: "0.7.3", build: null, integrity: null, calls: [{ method: "GET", path: "/v1/books/1", body: null }] };
    get.mockImplementation((path: string) => Promise.resolve(path === "/v1/trail" ? t : settings(false, 28462)));
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    goIn("/settings");
    const w = await mountScreen(SettingsScreen);
    const note = w.find(byId("settings-report-note")).text();
    expect(note).toContain("آخر 100 طلب");
    expect(w.find(byId("settings-report-address")).text()).toBe("https://github.com/studentofknowledge1/hadeth-encyclopedia/issues");
    expect(note).toContain("ليس فيه شيء من بياناتك");
    expect(note).toContain("وليس فيه شيء من بياناتك الخاصة.");
    // read when asked, the latest
    expect(get).not.toHaveBeenCalledWith("/v1/trail");
    await w.find(byId("settings-report-copy")).trigger("click");
    await flushPromises();
    expect(get).toHaveBeenCalledWith("/v1/trail");
    expect(writeText).toHaveBeenCalledWith("talib-hadith 0.7.3\ndata: no record (the content given directly)\npage: #/settings «الإعدادات»\ncalls (1, oldest first):\nGET /v1/books/1");
    expect(w.find(byId("settings-report-copy")).text()).toBe("نُسخ");
    expect(w.find(byId("settings-report-text")).text()).toContain("GET /v1/books/1");
  });

  it("shows whether the content and its index are open", async () => {
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    const w = await mountScreen(SettingsScreen);
    expect(w.find(byId("settings-status")).text()).toContain("مع الفهرس");
  });

  it("says when the content is open without its index, and when nothing is open", async () => {
    app.status = { ...NOTHING_OPEN, content: true, search: false, user: true };
    const w = await mountScreen(SettingsScreen);
    const status = w.find(byId("settings-status"));
    expect(status.text()).toContain("مفتوحة");
    expect(status.text()).not.toContain("مع الفهرس");
    app.status = { ...NOTHING_OPEN, content: false, search: false, user: true };
    await w.vm.$nextTick();
    expect(status.text()).toContain("غير مفتوحة");
  });

  it("shows the loopback server's setting and turns it on and off", async () => {
    const w = await mountScreen(SettingsScreen);
    expect(get).toHaveBeenCalledWith("/v1/settings");
    expect(state(w)).toEqual(["متوقف", "تشغيل"]);
    expect((w.find(byId("settings-loopback-port")).element as HTMLInputElement).value).toBe("28462");
    post.mockResolvedValueOnce(settings(true, 28462));
    await w.find(byId("settings-loopback-turn")).trigger("click");
    await flushPromises();
    expect(post).toHaveBeenLastCalledWith("/v1/settings", { loopback: { enabled: true } });
    expect(state(w)).toEqual(["يعمل", "إيقاف"]);
    post.mockResolvedValueOnce(settings(false, 28462));
    await w.find(byId("settings-loopback-turn")).trigger("click");
    await flushPromises();
    expect(post).toHaveBeenLastCalledWith("/v1/settings", { loopback: { enabled: false } });
    expect(state(w)).toEqual(["متوقف", "تشغيل"]);
  });

  it("links to the API's own page while the server runs, and only names its address while it does not", async () => {
    get.mockResolvedValue(settings(true, 30000));
    const w = await mountScreen(SettingsScreen);
    const link = w.find(byId("settings-loopback-docs"));
    expect([link.element.tagName, link.attributes("href"), link.text()]).toEqual(["A", "http://localhost:30000/docs/", "http://localhost:30000/docs/"]);
    for (const down of [settings(false, 30000), settings(true, 30000, false)]) {
      get.mockResolvedValue(down);
      const off = await mountScreen(SettingsScreen);
      expect(off.find(byId("settings-loopback-docs")).exists()).toBe(false);
      expect(off.find(byId("settings-loopback-docs-off")).text()).toContain("http://localhost:30000/docs/");
      expect(off.find('a[href^="http://localhost"]').exists()).toBe(false);
    }
  });

  it("changes the port, and sends nothing for a port that is not one or is the same", async () => {
    const w = await mountScreen(SettingsScreen);
    const field = w.find(byId("settings-loopback-port"));
    for (const v of ["abc", "0", "70000", "28462"]) await field.setValue(v);
    expect(post).not.toHaveBeenCalled();
    post.mockResolvedValueOnce(settings(false, 30000));
    await field.setValue("30000");
    await flushPromises();
    expect(post).toHaveBeenCalledWith("/v1/settings", { loopback: { port: 30000 } });
    expect(w.text()).toContain("http://localhost:30000/docs/");
    expect(w.find(byId("settings-loopback-taken")).exists()).toBe(false);
  });

  it("says when the server is on but not running (its port was taken as the app started), and only then", async () => {
    get.mockResolvedValue(settings(true, 28462, false));
    const w = await mountScreen(SettingsScreen);
    expect(state(w)).toEqual(["متوقف", "إيقاف"]);
    expect(w.find(byId("settings-loopback-down")).text()).toContain("28462");
    post.mockResolvedValueOnce(settings(true, 30000));
    await w.find(byId("settings-loopback-port")).setValue("30000");
    await flushPromises();
    expect(w.find(byId("settings-loopback-down")).exists()).toBe(false);
    get.mockResolvedValue(settings(false, 28462));
    const off = await mountScreen(SettingsScreen);
    expect(off.find(byId("settings-loopback-down")).exists()).toBe(false);
  });

  it("says a port is taken (409), changes nothing and puts the old port back", async () => {
    get.mockResolvedValue(settings(true, 28462));
    const w = await mountScreen(SettingsScreen);
    post.mockRejectedValueOnce(new ApiError(409, "conflict", "port 31000 is taken"));
    const field = w.find(byId("settings-loopback-port"));
    await field.setValue("31000");
    await flushPromises();
    expect(w.find(byId("settings-loopback-taken")).text()).toContain("31000");
    expect((field.element as HTMLInputElement).value).toBe("28462");
    expect(state(w)).toEqual(["يعمل", "إيقاف"]);
    expect(app.error).toBe("");
  });

  it("shows any other refusal as the screen's error", async () => {
    const w = await mountScreen(SettingsScreen);
    post.mockRejectedValueOnce(new ApiError(503, "user", "user.db is closed"));
    await w.find(byId("settings-loopback-turn")).trigger("click");
    await flushPromises();
    expect(app.error).toContain("user.db is closed");
    expect(w.find(byId("settings-loopback-taken")).exists()).toBe(false);
    expect(state(w)).toEqual(["متوقف", "تشغيل"]);
  });
});
