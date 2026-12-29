import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, USER_NEWER } from "../api";
import { type Backup, restored } from "../backup";
import { app } from "../store";
import { byId, mountScreen, notFound, choose, optionsOf } from "../test-helpers";
import CommentsScreen from "./CommentsScreen.vue";

const on = vi.hoisted(() => ({ android: false }));
const userExport = vi.fn();
const addCategory = vi.fn();
const addComment = vi.fn();
const addScope = vi.fn();
const deleteComment = vi.fn();
const renameCategory = vi.fn();
const moveCategory = vi.fn();
const updateScope = vi.fn();
/** The POSTs of the user's data by path, each given the body; GET /v1/user/export answers userExport, every other GET
 * an empty list. */
const posts: Record<string, (body: unknown) => unknown> = {
  "/v1/user/categories": (b) => addCategory(b),
  "/v1/user/comments": (b) => addComment(b),
  "/v1/user/comments/delete": (b) => deleteComment(b),
  "/v1/user/scopes": (b) => addScope(b),
  "/v1/user/categories/update": (b) => renameCategory(b),
  "/v1/user/categories/move": (b) => moveCategory(b),
  "/v1/user/scopes/update": (b) => updateScope(b),
};
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string) => (path === "/v1/user/export" ? userExport() : Promise.resolve([])),
  post: (path: string, body: unknown) => posts[path]?.(body) ?? Promise.reject(new Error(path)),
  get ANDROID() {
    return on.android;
  },
}));

const empty = { categories: [], comments: [], scopes: [] };
/** أ, with ب under it and ج under ب; د at the top. */
const nested = {
  categories: [
    { id: 1, parent_id: null, name: "أ", source_id: null },
    { id: 2, parent_id: 1, name: "ب", source_id: null },
    { id: 3, parent_id: 2, name: "ج", source_id: null },
    { id: 4, parent_id: null, name: "د", source_id: null },
  ],
  comments: [],
  scopes: [],
};
const settle = (): Promise<void> => new Promise((r) => setTimeout(r));
const submit = (el: Element | undefined | null): void => {
  el?.closest("form")?.dispatchEvent(new Event("submit", { cancelable: true }));
};
const one = {
  categories: [{ id: 1, parent_id: null, name: "فوائد", source_id: null }],
  comments: [{ id: 5, category_id: 1, node_id: 77, label: "ع", body: "نص", node_known: null }],
  scopes: [{ id: 2, name: "مجال", book_kind: 0, definition: "" }],
};

describe("CommentsScreen", () => {
  beforeEach(() => {
    app.error = "";
    userExport.mockReset().mockResolvedValue(empty);
    addCategory.mockReset().mockResolvedValue({ id: 1 });
    addComment.mockReset().mockResolvedValue({ id: 5 });
    deleteComment.mockReset();
    renameCategory.mockReset().mockResolvedValue({ id: 1 });
    moveCategory.mockReset().mockResolvedValue({ id: 1 });
    updateScope.mockReset().mockResolvedValue({ id: 2 });
  });

  it("with the data of a newer version says that they are safe, and is not empty", async () => {
    app.status.user_newer = true;
    const w = await mountScreen(CommentsScreen);
    app.status.user_newer = false;
    expect(userExport).not.toHaveBeenCalled();
    expect(w.find(byId("comments-newer")).text()).toBe(USER_NEWER);
    expect(w.text()).not.toContain("لا تعليقات هنا بعد");
  });

  it("adds a category and reloads", async () => {
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-name")).setValue("فوائد");
    userExport.mockResolvedValue(one);
    // the add button submits its form: the form is submitted once
    const form = w.find(byId("comments-category-add")).element.closest("form");
    expect(form).not.toBeNull();
    form?.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await new Promise((r) => setTimeout(r));
    expect(addCategory).toHaveBeenCalledTimes(1);
    expect(addCategory).toHaveBeenCalledWith({ parent: null, name: "فوائد" });
    expect(w.find(byId("comments-category-1")).exists()).toBe(true);
  });

  it("shows the comments of the chosen category", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    expect(w.findAll(byId("comments-comment"))).toHaveLength(1);
    await w.find(byId("comments-category-1")).trigger("click");
    expect(w.findAll(byId("comments-comment"))).toHaveLength(1);
    expect(w.find(byId("comments-comment")).text()).toContain("نص");
  });

  it("says when the filter matches none of the comments, not that there are none", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    await w.find('input[aria-label="ابحث في تعليقاتك"]').setValue("زكاة");
    expect(w.findAll(byId("comments-comment"))).toHaveLength(0);
    expect(w.find(byId("no-match")).text()).toBe("لا نتائج تطابق «زكاة».");
    expect(w.text()).not.toContain("لا تعليقات هنا بعد");
  });

  it("lists the scopes", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    // only the panel shown is drawn
    expect(w.find(byId("comments-scopes")).exists()).toBe(false);
    await w.find(byId("comments-tab-scopes")).trigger("click");
    expect(w.find(byId("comments-scopes")).text()).toContain("مجال");
    // a space between its name and its books
    expect(w.find(byId("comments-scope-books-2")).element.textContent).toMatch(/^ /);
  });

  it("keeps the name typed and shows the error when a write fails", async () => {
    addCategory.mockRejectedValue(new Error("user.db is busy"));
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-name")).setValue("فوائد");
    await w.find("form").trigger("submit");
    await new Promise((r) => setTimeout(r));
    expect(app.error).toContain("busy");
    expect((w.find(byId("comments-category-name")).element as HTMLInputElement).value).toBe("فوائد");
  });

  it("says a scope's name is taken before it is sent", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-tab-scopes")).trigger("click");
    await w.find(byId("comments-scope-name")).setValue("مجال ");
    expect(w.find(byId("comments-scope-taken")).text()).toBe("يوجد مجال بهذا الاسم؛ اختر اسمًا آخر.");
    expect(w.find(byId("comments-scope-add")).attributes("disabled")).toBeDefined();
    await w.find(byId("comments-scope-add")).element.closest("form")?.dispatchEvent(new Event("submit", { cancelable: true }));
    await new Promise((r) => setTimeout(r));
    expect(addScope).not.toHaveBeenCalled();
    await w.find(byId("comments-scope-name")).setValue("مجال آخر");
    expect(w.find(byId("comments-scope-taken")).exists()).toBe(false);
    expect(w.find(byId("comments-scope-add")).attributes("disabled")).toBeUndefined();
  });

  it("refuses a category's name already used, the name kept in its field", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-name")).setValue(" فوائد ");
    expect(w.find(byId("comments-category-taken")).text()).toBe("يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.");
    expect(w.find(byId("comments-category-add")).attributes("disabled")).toBeDefined();
    w.find(byId("comments-category-add")).element.closest("form")?.dispatchEvent(new Event("submit", { cancelable: true }));
    await new Promise((r) => setTimeout(r));
    expect(addCategory).not.toHaveBeenCalled();
    expect((w.find(byId("comments-category-name")).element as HTMLInputElement).value).toBe(" فوائد ");
    await w.find(byId("comments-category-name")).setValue("فوائد أخرى");
    expect(w.find(byId("comments-category-taken")).exists()).toBe(false);
    expect(w.find(byId("comments-category-add")).attributes("disabled")).toBeUndefined();
  });

  it("says the API's refusal of a name in use the same way and keeps the name", async () => {
    // a category of the name added meanwhile: the list shown did not have it
    addCategory.mockRejectedValue(new ApiError(409, "name_taken", "a category named «أحكام» already exists"));
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-name")).setValue("أحكام");
    w.find(byId("comments-category-add")).element.closest("form")?.dispatchEvent(new Event("submit", { cancelable: true }));
    await new Promise((r) => setTimeout(r));
    expect(addCategory).toHaveBeenCalledTimes(1);
    expect(app.error).toBe("");
    expect((w.find(byId("comments-category-name")).element as HTMLInputElement).value).toBe("أحكام");
    expect(w.find(byId("comments-category-taken")).text()).toBe("يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.");
    expect(w.find(byId("comments-category-add")).attributes("disabled")).toBeDefined();
  });

  it("deletes a comment after the confirmation, and one already gone is no error", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    deleteComment.mockImplementation(() => {
      userExport.mockResolvedValue(empty);
      return notFound();
    });
    const del = w.find(byId("comments-delete"));
    await del.trigger("click");
    expect(deleteComment).not.toHaveBeenCalled();
    await del.trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(deleteComment).toHaveBeenCalledWith({ id: 5 });
    expect(app.error).toBe("");
    expect(w.findAll(byId("comments-comment"))).toHaveLength(0);
  });

  it("reads a long list a page at a time, from the first for another filter", async () => {
    const many = Array.from({ length: 150 }, (_, i) => ({ id: i + 1, category_id: 1, node_id: 77, label: "ع", body: "نص " + i, node_known: null }));
    userExport.mockResolvedValue({ ...one, comments: many });
    const w = await mountScreen(CommentsScreen);
    const bodies = () => w.findAll(byId("comments-comment")).map((c) => c.find(".body").text());
    expect(bodies()).toHaveLength(50);
    const pager = () => w.find(byId("comments-pager"));
    await pager().find("[data-page='3']").trigger("click");
    expect(bodies()).toEqual(many.slice(100).map((c) => c.body));
    await w.find(".find").setValue("نص");
    expect(pager().find(byId("pager-status")).text()).toBe("الصفحة 1 من 3 | 1–50 من 150");
    expect(bodies()[0]).toBe("نص 0");
  });

  it("lists the categories as a tree, each under its parent", async () => {
    userExport.mockResolvedValue(nested);
    const w = await mountScreen(CommentsScreen);
    const rows = w.findAll("[data-depth]");
    expect(rows.map((r) => [r.text().replace(/\s+\S+$/, "").trim(), r.attributes("data-depth")])).toEqual([
      ["أ", "0"],
      ["ب", "1"],
      ["ج", "2"],
      ["د", "0"],
    ]);
  });

  it("renames a category in place: Enter saves, and the field closes", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-1")).trigger("click");
    const field = w.find(byId("comments-category-rename"));
    expect((field.element as HTMLInputElement).value).toBe("فوائد");
    await field.setValue(" لطائف ");
    submit(field.element);
    await settle();
    expect(renameCategory).toHaveBeenCalledWith({ id: 1, name: "لطائف" });
    expect(moveCategory).not.toHaveBeenCalled();
    expect(w.find(byId("comments-category-form")).exists()).toBe(false);
  });

  it("cancels a rename with Escape, nothing sent", async () => {
    userExport.mockResolvedValue(one);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-1")).trigger("click");
    await w.find(byId("comments-category-rename")).setValue("آخر");
    await w.find(byId("comments-category-rename")).trigger("keydown", { key: "Escape" });
    expect(w.find(byId("comments-category-form")).exists()).toBe(false);
    expect(w.find(byId("comments-category-1")).text()).toContain("فوائد");
    expect(renameCategory).not.toHaveBeenCalled();
  });

  it("says a rename to another category's name as it is typed, its own name allowed", async () => {
    userExport.mockResolvedValue(nested);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-2")).trigger("click");
    const field = w.find(byId("comments-category-rename"));
    await field.setValue(" أ ");
    expect(w.find(byId("comments-category-rename-taken")).text()).toBe("يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.");
    expect(w.find(byId("comments-category-save")).attributes("disabled")).toBeDefined();
    submit(field.element);
    await settle();
    expect(renameCategory).not.toHaveBeenCalled();
    expect((w.find(byId("comments-category-rename")).element as HTMLInputElement).value).toBe(" أ ");
    await field.setValue("ب ");
    expect(w.find(byId("comments-category-rename-taken")).exists()).toBe(false);
    expect(w.find(byId("comments-category-save")).attributes("disabled")).toBeUndefined();
    submit(field.element);
    await settle();
    // its own name: nothing to rename, nothing moved, the field closed
    expect(renameCategory).not.toHaveBeenCalled();
    expect(moveCategory).not.toHaveBeenCalled();
    expect(w.find(byId("comments-category-form")).exists()).toBe(false);
  });

  it("keeps the field open with the name when the API refuses it", async () => {
    userExport.mockResolvedValue(one);
    renameCategory.mockRejectedValue(new ApiError(409, "name_taken", "a category named «أحكام» already exists"));
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-1")).trigger("click");
    await w.find(byId("comments-category-rename")).setValue("أحكام");
    submit(w.find(byId("comments-category-rename")).element);
    await settle();
    expect(app.error).toBe("");
    expect((w.find(byId("comments-category-rename")).element as HTMLInputElement).value).toBe("أحكام");
    expect(w.find(byId("comments-category-rename-taken")).exists()).toBe(true);
    expect(w.find(byId("comments-category-save")).attributes("disabled")).toBeDefined();
  });

  it("offers to move a category to the top or under any category but itself and those it holds", async () => {
    userExport.mockResolvedValue(nested);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-2")).trigger("click");
    const list = w.get(byId("comments-category-parent"));
    expect(optionsOf(w, "comments-category-parent")).toEqual(["في الأعلى", "أ", "د"]);
    expect(list.text()).toBe("أ");
    await choose(w, "comments-category-parent", "د");
    submit(list.element);
    await settle();
    expect(moveCategory).toHaveBeenCalledWith({ id: 2, parent: 4 });
    expect(renameCategory).not.toHaveBeenCalled();
  });

  it("moves a category to the top", async () => {
    userExport.mockResolvedValue(nested);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-3")).trigger("click");
    // ج holds nothing: every other category is offered, indented by its depth
    expect(optionsOf(w, "comments-category-parent")).toEqual(["في الأعلى", "أ", "ب", "د"]);
    expect(w.findAll(byId("comments-category-parent-option")).map((o) => o.attributes("style") !== undefined)).toEqual([false, false, true, false]);
    await choose(w, "comments-category-parent", "في الأعلى");
    submit(w.get(byId("comments-category-parent")).element);
    await settle();
    expect(moveCategory).toHaveBeenCalledWith({ id: 3, parent: null });
  });

  it("renames and moves in one save, the name first", async () => {
    userExport.mockResolvedValue(nested);
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-category-edit-4")).trigger("click");
    await w.find(byId("comments-category-rename")).setValue("هـ");
    await choose(w, "comments-category-parent", "ج");
    submit(w.find(byId("comments-category-rename")).element);
    await settle();
    expect(renameCategory).toHaveBeenCalledWith({ id: 4, name: "هـ" });
    expect(moveCategory).toHaveBeenCalledWith({ id: 4, parent: 3 });
    expect(renameCategory.mock.invocationCallOrder[0]).toBeLessThan(moveCategory.mock.invocationCallOrder[0] ?? 0);
  });

  it("edits a scope's name and books, its own name allowed, another's said", async () => {
    userExport.mockResolvedValue({ ...one, scopes: [one.scopes[0], { id: 3, name: "آخر", book_kind: 0, definition: JSON.stringify({ books: [7] }) }] });
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-tab-scopes")).trigger("click");
    await w.find(byId("comments-scope-edit-3")).trigger("click");
    const field = w.find(byId("comments-scope-rename"));
    expect((field.element as HTMLInputElement).value).toBe("آخر");
    await field.setValue("مجال");
    expect(w.find(byId("comments-scope-rename-taken")).text()).toBe("يوجد مجال بهذا الاسم؛ اختر اسمًا آخر.");
    expect(w.find(byId("comments-scope-save")).attributes("disabled")).toBeDefined();
    submit(field.element);
    await settle();
    expect(updateScope).not.toHaveBeenCalled();
    await field.setValue(" آخر ");
    expect(w.find(byId("comments-scope-rename-taken")).exists()).toBe(false);
    await field.setValue("مجال جديد");
    // the mock lists no books: they are chosen through the picker's model
    (w.vm as unknown as { scopeRebooks: number[] }).scopeRebooks = [7, 8];
    submit(field.element);
    await settle();
    expect(updateScope).toHaveBeenCalledWith({ id: 3, name: "مجال جديد", book_kind: 0, definition: JSON.stringify({ books: [7, 8] }) });
    expect(w.find(byId("comments-scope-form")).exists()).toBe(false);
  });

  it("keeps a scope's own definition when its books are not changed, and Escape cancels", async () => {
    userExport.mockResolvedValue({ ...one, scopes: [{ id: 2, name: "مجال", book_kind: 1, definition: "<Book ID='3'/>" }] });
    const w = await mountScreen(CommentsScreen);
    await w.find(byId("comments-tab-scopes")).trigger("click");
    await w.find(byId("comments-scope-edit-2")).trigger("click");
    // in the open book list Escape only closes the list
    await w.find(byId("comments-scope-rebooks")).find("[popover] input").trigger("keydown", { key: "Escape" });
    expect(w.find(byId("comments-scope-form")).exists()).toBe(true);
    await w.find(byId("comments-scope-rename")).trigger("keydown", { key: "Escape" });
    expect(w.find(byId("comments-scope-form")).exists()).toBe(false);
    await w.find(byId("comments-scope-edit-2")).trigger("click");
    await w.find(byId("comments-scope-rename")).setValue("مجال الأصل");
    submit(w.find(byId("comments-scope-rename")).element);
    await settle();
    expect(updateScope).toHaveBeenCalledWith({ id: 2, name: "مجال الأصل", book_kind: 1, definition: "<Book ID='3'/>" });
  });

  it("after a restore says where the data of before are, and on Android, where nobody can open that place, until when to undo", async () => {
    const path = "/data/user/0/talib/backups/before-restore.json";
    const said = async (android: boolean, before: Backup | null): Promise<string> => {
      on.android = android;
      restored.value = { kept: path, before };
      const w = await mountScreen(CommentsScreen);
      await w.find(byId("comments-tab-backup")).trigger("click");
      on.android = false;
      const text = w.find(byId("backup-restored")).text();
      restored.value = null;
      return text;
    };
    const before = {} as Backup;
    expect(await said(false, before)).toContain(path);
    expect(await said(false, null)).toContain(path);
    const phone = await said(true, before);
    expect(phone).not.toContain(path);
    expect(phone).toContain("تراجع");
    expect(phone).toContain("لك أن تتراجع ما لم تغلق البرنامج.");
    expect(await said(true, null)).toBe("عادت بياناتك كما كانت قبل الاستعادة.");
  });
});
