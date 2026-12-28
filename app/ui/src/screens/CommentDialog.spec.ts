import { flushPromises, mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import { ApiError, type Schemas } from "../api";
import { app } from "../store";
import { byId } from "../test-helpers";
import CommentDialog from "./CommentDialog.vue";

const addComment = vi.fn();
const addCategory = vi.fn();
const updateComment = vi.fn();
const categories = vi.fn(() => Promise.resolve<Schemas["UserCategory"][]>([{ id: 1, parent_id: null, name: "فوائد", source_id: null }]));
const posts: Record<string, (body: unknown) => unknown> = {
  "/v1/user/comments": (b) => addComment(b),
  "/v1/user/categories": (b) => addCategory(b),
  "/v1/user/comments/update": (b) => updateComment(b),
};
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string) => (path === "/v1/user/categories" ? categories() : Promise.reject(new Error(path))),
  post: (path: string, body: unknown) => posts[path]?.(body) ?? Promise.reject(new Error(path)),
}));

describe("CommentDialog", () => {
  it("stays open with the text when saving fails, and makes a new category once", async () => {
    addCategory.mockResolvedValue({ id: 9 });
    addComment.mockRejectedValueOnce(new Error("user.db is busy")).mockResolvedValueOnce({ id: 5 });
    const w = mount(CommentDialog, { props: { visible: true, node: 6 }, attachTo: document.body });
    await flushPromises();
    const vm = w.vm as unknown as { body: string; newCategory: string; save: () => Promise<void> };
    vm.body = "نص";
    vm.newCategory = "أحكام";
    await vm.save();
    expect(w.emitted("saved")).toBeUndefined();
    expect(app.error).toContain("busy");
    expect(vm.body).toBe("نص");
    await vm.save();
    expect(addCategory).toHaveBeenCalledTimes(1);
    expect(addCategory).toHaveBeenCalledWith({ parent: null, name: "أحكام" });
    expect(addComment).toHaveBeenLastCalledWith({ category: 9, node_id: 6, label: "", body: "نص" });
    expect(w.emitted("saved")).toHaveLength(1);
    w.unmount();
  });

  it("saves with a category alone, no comment written", async () => {
    addComment.mockReset().mockResolvedValue({ id: 1 });
    const w = mount(CommentDialog, { props: { visible: true, node: 6, title: "ط" }, attachTo: document.body });
    await flushPromises();
    expect(document.querySelector('[data-robotframework-id="comments-save"]')?.hasAttribute("disabled")).toBe(false);
    await (w.vm as unknown as { save: () => Promise<void> }).save();
    await flushPromises();
    expect(addComment).toHaveBeenCalledTimes(1);
    expect(w.emitted("saved")).toHaveLength(1);
    w.unmount();
  });

  it("refuses a new category's name already used, the name kept, nothing sent", async () => {
    addCategory.mockReset();
    addComment.mockReset();
    const w = mount(CommentDialog, { props: { visible: true, node: 6 }, attachTo: document.body });
    await flushPromises();
    const vm = w.vm as unknown as { body: string; newCategory: string; save: () => Promise<void> };
    vm.body = "نص";
    vm.newCategory = "فوائد ";
    await flushPromises();
    expect(document.querySelector('[data-robotframework-id="comments-category-new-taken"]')?.textContent?.trim()).toBe("يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.");
    expect(document.querySelector('[data-robotframework-id="comments-save"]')?.hasAttribute("disabled")).toBe(true);
    await vm.save();
    expect(addCategory).not.toHaveBeenCalled();
    expect(addComment).not.toHaveBeenCalled();
    expect(vm.newCategory).toBe("فوائد ");
    expect(w.emitted("saved")).toBeUndefined();
    w.unmount();
  });

  it("says the API's refusal of a name in use and keeps the name", async () => {
    app.error = "";
    addCategory.mockReset().mockRejectedValue(new ApiError(409, "name_taken", "a category named «أحكام» already exists"));
    addComment.mockReset();
    const w = mount(CommentDialog, { props: { visible: true, node: 6 }, attachTo: document.body });
    await flushPromises();
    const vm = w.vm as unknown as { body: string; newCategory: string; save: () => Promise<void> };
    vm.body = "نص";
    vm.newCategory = "أحكام";
    await vm.save();
    await flushPromises();
    expect(addCategory).toHaveBeenCalledTimes(1);
    expect(addComment).not.toHaveBeenCalled();
    expect(app.error).toBe("");
    expect(vm.newCategory).toBe("أحكام");
    expect(document.querySelector('[data-robotframework-id="comments-category-new-taken"]')).not.toBeNull();
    expect(w.emitted("saved")).toBeUndefined();
    w.unmount();
  });

  it("keeps what is typed while the categories are still loading", async () => {
    type Rows = Awaited<ReturnType<typeof categories>>;
    let answer: (v: Rows) => void = () => undefined;
    categories.mockImplementationOnce(() => new Promise<Rows>((r) => (answer = r)));
    const w = mount(CommentDialog, { props: { visible: true, node: 6, title: "صحيح البخاري" }, attachTo: document.body });
    const vm = w.vm as unknown as { label: string; category: number | null };
    expect(vm.label).toBe("صحيح البخاري");
    vm.label = "ملاحظة";
    answer([{ id: 1, parent_id: null, name: "فوائد", source_id: null }]);
    await flushPromises();
    expect(vm.label).toBe("ملاحظة");
    expect(vm.category).toBe(1);
    w.unmount();
  });

  it("moves a comment being edited to another category, listed as a tree", async () => {
    categories.mockImplementationOnce(() =>
      Promise.resolve([
        { id: 1, parent_id: null, name: "فوائد", source_id: null },
        { id: 2, parent_id: null, name: "أحكام", source_id: null },
        { id: 3, parent_id: 1, name: "لطائف", source_id: null },
      ]),
    );
    updateComment.mockReset().mockResolvedValue({ id: 5 });
    const comment = { id: 5, category_id: 1, node_id: 6, label: "ل", body: "نص", node_known: null, created_at: "", text: null };
    const w = mount(CommentDialog, { props: { visible: true, node: 6, comment }, attachTo: document.body });
    await flushPromises();
    expect(document.querySelector(byId("comments-category-pick"))?.textContent?.trim()).toBe("فوائد");
    // each under its parent, indented
    const options = [...document.querySelectorAll<HTMLElement>(byId("comments-category-pick-option"))];
    expect(options.map((o) => [o.textContent?.trim(), o.style.paddingInlineStart !== ""])).toEqual([["فوائد", false], ["لطائف", true], ["أحكام", false]]);
    const vm = w.vm as unknown as { category: number | null; save: () => Promise<void> };
    vm.category = 2;
    await vm.save();
    expect(updateComment).toHaveBeenCalledWith({ id: 5, category: 2, label: "ل", body: "نص" });
    expect(w.emitted("saved")).toHaveLength(1);
    w.unmount();
  });

  it("keeps a comment being edited in its category when none other is chosen", async () => {
    updateComment.mockReset().mockResolvedValue({ id: 5 });
    const comment = { id: 5, category_id: 1, node_id: 6, label: "", body: "نص", node_known: null, created_at: "", text: null };
    const w = mount(CommentDialog, { props: { visible: true, node: 6, comment }, attachTo: document.body });
    await flushPromises();
    const vm = w.vm as unknown as { body: string; save: () => Promise<void> };
    vm.body = "نص معدل";
    await vm.save();
    expect(updateComment).toHaveBeenCalledWith({ id: 5, category: 1, label: "", body: "نص معدل" });
    w.unmount();
  });
});
