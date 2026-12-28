import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, expect, it, vi } from "vitest";
import { forgetTakhreej } from "../takhreej";
import { byId } from "../test-helpers";
import CopyMenu from "./CopyMenu.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const cited = { content: "حدثنا <متن>إنما الأعمال</متن>", book: "صحيح البخاري", number: "1", part: 1, page: 6 };
const one = { id: 5, book_id: 1, title: "صحيح البخاري", author: "البخاري", author_death_year: 256, cited_as: "صحيحه", number: "1", part: 1, page: 6, groups: [1] };
const writeText = vi.fn();

// jsdom shows no popover, and a thing not shown takes no focus
const shown = document.createElement("style");
shown.textContent = "[popover] { display: block !important; }";

beforeEach(() => {
  document.head.append(shown);
  forgetTakhreej();
  get.mockReset().mockResolvedValue([one, { ...one, id: 102, number: "54", page: 20 }]);
  writeText.mockReset().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
});

const menu = (props: Record<string, unknown> = {}) =>
  mount(CopyMenu, { props: { cited, hadith: 5, opening: "إنما الأعمال", ids: "c", ...props }, attachTo: document.body });
const items = (w: ReturnType<typeof menu>) => w.findAll("[role=menuitem]").map((i) => i.attributes("data-robotframework-id"));

it("offers the three, the takhreej counted, the first under the keyboard; one taken closes it and is told", async () => {
  const w = menu();
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  expect(items(w)).toEqual(["c-text", "c-matn", "c-takhreej"]);
  expect(document.activeElement).toBe(w.get(byId("c-text")).element);
  expect(w.get(byId("c-takhreej")).text()).toContain("روايتان");
  await w.get(byId("c-takhreej")).trigger("click");
  await flushPromises();
  expect(writeText).toHaveBeenCalledWith(
    "تخريج حديث «إنما الأعمال» (صحيح البخاري، حديث 1)، في موضعين:\n\nالبخاري في «صحيحه» (1/6) برقم (1)\nالبخاري في «صحيحه» (1/20) برقم (54)");
  expect(w.find(byId("c-menu")).exists()).toBe(false);
  expect(w.get(byId("c-said")).text()).toBe("نُسخ التخريج");
  expect(w.get(byId("c-said")).attributes("role")).toBe("status");
});

it("goes along the choices by the arrows, past one that is off, and closes at Escape", async () => {
  const w = menu({ cited: { ...cited, content: "بمثله" }, first: "takhreej" });
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  expect(items(w)).toEqual(["c-takhreej", "c-text", "c-matn"]);
  const press = (key: string) => w.get(byId("c-menu")).trigger("keydown", { key });
  await press("ArrowDown");
  expect(document.activeElement).toBe(w.get(byId("c-text")).element);
  await press("ArrowDown");
  expect(document.activeElement).toBe(w.get(byId("c-takhreej")).element);
  await press("Escape");
  expect(w.find(byId("c-menu")).exists()).toBe(false);
  expect(document.activeElement).toBe(w.get(byId("c")).element);
  expect(writeText).not.toHaveBeenCalled();
});

it("closes at a second press of its button", async () => {
  const w = menu();
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  expect(w.find(byId("c-menu")).exists()).toBe(false);
});

it("copies a text that is no hadith at once", async () => {
  const w = menu({ hadith: null });
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  expect(writeText).toHaveBeenCalledWith("حدثنا إنما الأعمال\n\n(صحيح البخاري، حديث 1، جزء 1 صفحة 6)");
  expect(w.find(byId("c-menu")).exists()).toBe(false);
  expect(w.get(byId("c-said")).text()).toBe("نُسخ النص");
});

it("says when it could not copy", async () => {
  get.mockRejectedValue(new Error("x"));
  const w = menu();
  await w.get(byId("c")).trigger("click");
  await flushPromises();
  await w.get(byId("c-takhreej")).trigger("click");
  await flushPromises();
  expect(w.get(byId("c-said")).text()).toBe("تعذّر النسخ");
  expect(writeText).not.toHaveBeenCalled();
});
