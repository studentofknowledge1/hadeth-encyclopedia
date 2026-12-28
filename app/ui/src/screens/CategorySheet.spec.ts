import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { forgetSoundness } from "../soundness";
import { byId } from "../test-helpers";
import CategorySheet from "./CategorySheet.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));
const writeText = vi.fn();
const print = vi.fn();

const ruling = { scholar_name: "الترمذي", scholar_id: 1, text: "حسن", route: null, source: { node_id: 1, book_id: 1, book_title: "جامع الترمذي", part: 1, page: 9, hadith_number: null, link_ids: [] } };

beforeEach(() => {
  forgetSoundness();
  writeText.mockReset().mockResolvedValue(undefined);
  print.mockReset();
  window.print = print;
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  get.mockReset().mockImplementation((path: string, { ids }: { ids: string }) => {
    const all = ids.split(",").map(Number);
    return Promise.resolve(path === "/v1/nodes/texts"
      ? all.map((id) => ({ id, book_title: "كتاب", number: String(id), part: 1, page: id, content: `سند <متن نوع="مرفوع">متن ${id} </متن>` }))
      : all.map((id) => ({ id, rulings: id === 1 ? [ruling] : [], objection: null, others: 0, more: [], origins: [], in_sahih: false })));
  });
});
afterEach(() => (document.body.innerHTML = ""));

const comment = (node_id: number, body = "") => ({ id: node_id, category_id: 1, node_id, label: "ع", body, node_known: null, created_at: "", text: null });
const sheet = (comments: ReturnType<typeof comment>[]) =>
  mount(CategorySheet, { props: { title: "خطبة", comments }, attachTo: document.body });
async function take(w: ReturnType<typeof sheet>, what: string): Promise<void> {
  await w.get(byId("comments-sheet")).trigger("click");
  await flushPromises();
  await w.get(byId(`comments-sheet-${what}`)).trigger("click");
  await new Promise((r) => setTimeout(r, 5));
  await flushPromises();
}

it("copies every hadith in the page's order, with its reference, its ruling and the comment", async () => {
  await take(sheet([comment(2, "أقوله أولا"), comment(1)]), "copy");
  expect(writeText).toHaveBeenCalledWith(
    "خطبة\n\n1. متن 2\n(كتاب، حديث 2، جزء 1 صفحة 2)\nالتعليق: أقوله أولا\n\n2. متن 1\n(كتاب، حديث 1، جزء 1 صفحة 1)\nالترمذي: «حسن» (جامع الترمذي، جزء 1 صفحة 9)");
});

it("reads a long category whole, and prints it as a sheet that goes once it is printed", async () => {
  await take(sheet(Array.from({ length: 230 }, (_, i) => comment(i + 1))), "print");
  expect(get.mock.calls.filter(([path]) => path === "/v1/nodes/texts")).toHaveLength(3);
  expect(document.querySelectorAll(".print-sheet li")).toHaveLength(230);
  expect(document.querySelector(".print-sheet")?.parentElement).toBe(document.body);
  await vi.waitFor(() => expect(print).toHaveBeenCalledTimes(1));
  window.dispatchEvent(new Event("afterprint"));
  await flushPromises();
  expect(document.querySelector(".print-sheet")).toBeNull();
});
