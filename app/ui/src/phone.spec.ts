import { mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const ofWindow = vi.fn();
vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  ofWindow: (...a: unknown[]) => ofWindow(...a),
}));

import { card } from "./narratorCard";
import { type Fetch, fetching, stepOut, untilHere } from "./phone";
import { go, open } from "./router";
import FetchScreen from "./screens/FetchScreen.vue";
import { activePath, resetTabs, tabs } from "./tabs";
import { termCard } from "./termCard";

const MB = 2 ** 20;
const none: Fetch = { state: "none", done: 0, total: 600 * MB, why: null, needed: 2048 * MB, free: 4096 * MB };

describe("the phone's Back", () => {
  beforeEach(() => resetTabs("/books"));

  it("leaves the program only from the first place of the first tab", () => {
    expect(stepOut()).toBe(false);
    go("/settings");
    expect(stepOut()).toBe(true);
    expect(activePath()).toBe("/books");
    expect(stepOut()).toBe(false);
  });

  it("closes a tab at its first place, and shows the one it was opened from", () => {
    open("/book/1");
    open("/book/2");
    tabs.list.forEach((t) => (t.used = t.id === 0 ? 50 : t.id));
    go("/node/5");
    stepOut();
    expect(activePath()).toBe("/book/2");
    stepOut();
    expect(activePath()).toBe("/books");
    expect(tabs.list.map((t) => t.stack[0])).toEqual(["/books", "/book/1"]);
  });

  it("closes first what is open over the page", () => {
    go("/settings");
    document.body.innerHTML = "<dialog></dialog>";
    const dialog = document.querySelector("dialog") as HTMLDialogElement;
    dialog.showModal();
    card.id = 7;
    termCard.term = 56;
    expect(stepOut()).toBe(true);
    expect(dialog.open).toBe(false);
    // the card of a term in the narrator's grade, then his
    expect(stepOut()).toBe(true);
    expect(termCard.term).toBeNull();
    expect(card.id).toBe(7);
    expect(stepOut()).toBe(true);
    expect(card.id).toBeNull();
    expect(activePath()).toBe("/settings");
    document.body.innerHTML = "";
  });
});

describe("the data on Android", () => {
  beforeEach(() => ofWindow.mockReset());

  it("is waited for until it is here", async () => {
    vi.useFakeTimers();
    ofWindow.mockResolvedValueOnce(none).mockResolvedValueOnce({ ...none, state: "running", done: 5 }).mockResolvedValue({ ...none, state: "here" });
    const here = untilHere();
    await vi.advanceTimersByTimeAsync(0);
    expect(fetching.value?.state).toBe("none");
    await vi.advanceTimersByTimeAsync(700);
    expect(fetching.value?.done).toBe(5);
    await vi.advanceTimersByTimeAsync(700);
    await here;
    expect(fetching.value).toBeNull();
    vi.useRealTimers();
  });

  it("is fetched on Wi-Fi alone, unless the person says otherwise", async () => {
    ofWindow.mockResolvedValue(none);
    const w = mount(FetchScreen, { props: { fetch: none } });
    expect(w.text()).toContain("600 ميغابايت");
    expect(w.text()).toContain("2 جيغابايت");
    await w.get('[data-robotframework-id="fetch-start"]').trigger("click");
    expect(ofWindow).toHaveBeenCalledWith("/window/fetch/start", { metered: false });
    await w.get('[data-robotframework-id="fetch-wifi"]').setValue(false);
    await w.get('[data-robotframework-id="fetch-start"]').trigger("click");
    expect(ofWindow).toHaveBeenCalledWith("/window/fetch/start", { metered: true });
  });

  it("is not begun without the room for it", () => {
    const w = mount(FetchScreen, { props: { fetch: { ...none, free: 1024 * MB } } });
    expect(w.get('[data-robotframework-id="fetch-start"]').attributes("disabled")).toBeDefined();
    expect(w.text()).toContain("أفرغ مساحة");
  });

  it("says that it waits for Wi-Fi, and lets the person take another network", async () => {
    ofWindow.mockResolvedValue(none);
    const w = mount(FetchScreen, { props: { fetch: { ...none, state: "waiting", why: "wifi" } } });
    expect(w.text()).toContain("ينتظر التنزيل شبكة Wi-Fi");
    await w.get('[data-robotframework-id="fetch-metered"]').trigger("click");
    expect(ofWindow).toHaveBeenCalledWith("/window/fetch/start", { metered: true });
  });

  it("says that a file is copied, not fetched", () => {
    const w = mount(FetchScreen, { props: { fetch: { ...none, state: "running", done: 5, why: "copy" } } });
    expect(w.text()).toContain("يُنسخ الملف");
    expect(w.text()).toContain("إلغاء النسخ");
  });
});
