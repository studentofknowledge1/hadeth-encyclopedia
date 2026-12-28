import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import BookOffer, { forgetBooks } from "./BookOffer.vue";

const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));
const get = vi.hoisted(() => vi.fn());
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get }));

const offered = async (query: string): Promise<ReturnType<typeof mount>> => {
  const w = mount(BookOffer, { props: { query, say: "افتح الكتاب:" }, slots: { default: "لا كتاب بهذا الاسم." } });
  await flushPromises();
  return w;
};

describe("a book typed where it is not looked for", () => {
  beforeEach(() => {
    forgetBooks();
    get.mockReset().mockResolvedValue([{ book_id: 83, title: "فتح المغيث بشرح ألفية الحديث" }, { book_id: 34, title: "فتح الباري شرح صحيح البخاري" }]);
  });

  it("is offered to be opened, a click away", async () => {
    const w = await offered("فَتْح المغيث");
    expect(w.text()).toBe("افتح الكتاب:  فتح المغيث بشرح ألفية الحديث");
    await w.find("a").trigger("click");
    expect(open).toHaveBeenCalledWith("/book/83");
    expect((await offered("فتح")).findAll("a")).toHaveLength(2);
    expect(get).toHaveBeenCalledOnce();
  });

  it("is nothing for two letters, a name of no book, or while the books cannot be read", async () => {
    expect((await offered("فت")).text()).toBe("لا كتاب بهذا الاسم.");
    expect((await offered("صدوق")).text()).toBe("لا كتاب بهذا الاسم.");
    forgetBooks();
    get.mockRejectedValueOnce(new Error("no"));
    expect((await offered("فتح")).text()).toBe("لا كتاب بهذا الاسم.");
  });
});
