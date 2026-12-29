<script setup lang="ts">
import { vEscapeClears } from "../escapeClears";
import { tabState } from "../tabs";
import { keptFilter } from "../listState";
import BookPicker from "./BookPicker.vue";
import OptionPicker from "./OptionPicker.vue";
import { computed, nextTick, onMounted, ref } from "vue";
import { ApiError, get, orNull, post, saveFile, USER_NEWER, type Schemas } from "../api";
import { filterable, filterBy } from "../arabic";
import { type Backup, backupNow, dayOf, fileName, readBackup, restoreBackup, restored, undoRestore } from "../backup";
import { ANDROID } from "../phone";
import { ar, num } from "../prefs";
import { app, clearError, guarded } from "../store";
import CategorySheet from "./CategorySheet.vue";
import CommentDialog from "./CommentDialog.vue";
import ConfirmButton from "./ConfirmButton.vue";
import ModalDialog from "./ModalDialog.vue";
import NoMatch from "./NoMatch.vue";
import PillBar from "./PillBar.vue";
import ReferenceLink from "./ReferenceLink.vue";
import ListPager from "./ListPager.vue";
import { pageOf, usePager } from "../pager";
import { heldBy, treeOrder } from "../categories";


/** The references of the comments' texts, read in `/v1/nodes/cards` calls of this many ids, side by side. */
const BATCH = 500;

const data = ref<Schemas["UserData"]>({ categories: [], comments: [], scopes: [], import_log: [], settings: {}, saved_at: null, window: null });
const category = ref<number | null>(null);
const categoryName = ref("");
// the comments' filter stays when the person comes back from a text opened from a comment (listState.ts)
const filter = keptFilter("comments.filter");
const editing = ref<Schemas["UserComment"] | null>(null);
const dialog = ref(false);
const scopeName = ref("");
const scopeBooks = ref<number[]>([]);
const books = ref<Schemas["BookListing"][]>([]);
/** A commented text's book and hadith number (its card), read once. */
const cites = ref<Record<number, { book: string | null; number: string | null }>>({});
/** «صحيح البخاري · حديث ٣», the line beside a comment's title. */
function refLine(id: number): string {
  const c = cites.value[id];
  return c === undefined ? "" : `${c.book ?? ""}${c.number ? " · حديث " + ar(c.number) : ""}`;
}
const tab = tabState("comments.tab", "comments");

const tabs = computed(() => [
  { value: "comments", label: "تعليقاتي", count: num(data.value.comments.length), id: "comments-tab-comments" },
  { value: "scopes", label: "المجالات", count: num(data.value.scopes.length), id: "comments-tab-scopes" },
  { value: "backup", label: "النسخ الاحتياطي", id: "comments-tab-backup" },
]);

const inCategory = computed(() => data.value.comments.filter((c) => category.value === null || c.category_id === category.value));
const shownCategory = computed(() => data.value.categories.find((c) => c.id === category.value)?.name ?? "");
const commentList = computed(() => filterable(inCategory.value, (c) => [c.body, c.label]));
const visible = computed(() => filterBy(commentList.value, filter.value));
/** There can be thousands of comments: read a page at a time (pager.ts), from the first for
 *  another filter or category. */
const commentsPager = usePager(undefined, [filter, category]);
const commentsTop = ref<HTMLElement | null>(null);
const counts = computed(() => {
  const m = new Map<number, number>();
  for (const c of data.value.comments) m.set(c.category_id, (m.get(c.category_id) ?? 0) + 1);
  return m;
});

function pickCategory(id: number | null): void {
  category.value = id;
}

/** Reads the user's data again; an error shown by the write before it stays shown. */
async function reload(): Promise<void> {
  const d = await guarded(() => get("/v1/user/export"));
  if (d !== undefined) data.value = d;
  if (category.value !== null && !data.value.categories.some((c) => c.id === category.value)) category.value = null;
  const ids = [...new Set(data.value.comments.map((c) => c.node_id))].filter((id) => !(id in cites.value));
  const batches: number[][] = [];
  for (let i = 0; i < ids.length; i += BATCH) batches.push(ids.slice(i, i + BATCH));
  const nodes = (await guarded(() => Promise.all(batches.map((b) => get("/v1/nodes/cards", { ids: b.join(",") })))))?.flat() ?? [];
  if (nodes.length > 0) {
    cites.value = {
      ...cites.value,
      ...Object.fromEntries(nodes.map((n) => [n.id, { book: n.book_title ?? null, number: n.number?.trim() || null }])),
    };
  }
}

/** Runs a write the person asked for; the data is read again after it, and `done` runs only when it worked. */
async function write<T>(work: () => Promise<T>, done: () => void = () => undefined): Promise<void> {
  clearError();
  const r = await guarded(work);
  if (r !== undefined) done();
  await reload();
}

/** A category's name is its own (the API refuses one in use, `name_taken`, the names compared trimmed): the form
 *  says so as the name is typed, as the scope's does, and keeps the name for the person to change. A refusal the list
 *  did not foresee (a category added meanwhile) is said the same way. */
const refusedName = ref<string | null>(null);
const categoryTaken = computed(() => {
  const name = categoryName.value.trim();
  return name !== "" && (name === refusedName.value || data.value.categories.some((c) => c.name.trim() === name));
});
async function newCategory(): Promise<void> {
  const name = categoryName.value.trim();
  if (name === "" || categoryTaken.value) return;
  await write(async () => {
    try {
      return await post("/v1/user/categories", { parent: null, name });
    } catch (e) {
      if (!(e instanceof ApiError && e.code === "name_taken")) throw e;
      refusedName.value = name;
      return undefined;
    }
  }, () => (categoryName.value = ""));
}
/** The categories as a tree, each under its parent. */
const tree = computed(() => treeOrder(data.value.categories));

/** The category being changed in place (its name and where it sits): one at a time. */
const editingCategory = ref<number | null>(null);
const renameTo = ref("");
const moveTo = ref<number | null>(null);
const refusedRename = ref<string | null>(null);
const renameInput = ref<HTMLInputElement[]>([]);
function editCategory(c: Schemas["UserCategory"]): void {
  editingCategory.value = c.id;
  renameTo.value = c.name;
  moveTo.value = c.parent_id;
  refusedRename.value = null;
  void nextTick(() => renameInput.value[0]?.focus());
}
function cancelCategory(): void {
  editingCategory.value = null;
}
const edited = computed(() => data.value.categories.find((c) => c.id === editingCategory.value));
/** Its own name is allowed (also where another already shares it); another category's is said as it is typed. */
const renameTaken = computed(() => {
  const name = renameTo.value.trim();
  const own = edited.value;
  if (name === "" || own === undefined || name === own.name.trim()) return false;
  return name === refusedRename.value || data.value.categories.some((c) => c.id !== own.id && c.name.trim() === name);
});
/** Where it can go: the top, or any category that is neither it nor one it holds (the API refuses those, `cycle`). */
const moveTargets = computed(() => {
  const id = editingCategory.value;
  if (id === null) return [];
  const held = heldBy(data.value.categories, id);
  return tree.value.filter((p) => !held.has(p.cat.id));
});
/** Saves the name, then the place; a name the API refuses keeps the field open with it, and nothing is moved. */
async function saveCategory(): Promise<void> {
  const own = edited.value;
  const name = renameTo.value.trim();
  if (own === undefined || name === "" || renameTaken.value) return;
  const parent = moveTo.value;
  await write(async () => {
    if (name !== own.name.trim()) {
      try {
        await post("/v1/user/categories/update", { id: own.id, name });
      } catch (e) {
        if (!(e instanceof ApiError && e.code === "name_taken")) throw e;
        refusedRename.value = name;
        return undefined;
      }
    }
    if (parent !== own.parent_id) await post("/v1/user/categories/move", { id: own.id, parent });
    return true;
  }, cancelCategory);
}

// one already gone (404) is no error: the list is read again
const removeComment = (id: number): Promise<void> => write(() => orNull(post("/v1/user/comments/delete", { id })));
const removeCategory = (id: number): Promise<void> => write(() => orNull(post("/v1/user/categories/delete", { id })));
const removeScope = (id: number): Promise<void> => write(() => orNull(post("/v1/user/scopes/delete", { id })));
/** A scope's name is its own (user.db refuses a second scope of the same name): the form says so before it is sent. */
const scopeTaken = computed(() => data.value.scopes.some((s) => s.name.trim() === scopeName.value.trim()));
async function newScope(): Promise<void> {
  if (scopeName.value.trim() === "" || scopeTaken.value) return;
  await write(() => post("/v1/user/scopes", { name: scopeName.value.trim(), book_kind: 0, definition: JSON.stringify({ books: scopeBooks.value }) }), () => {
    scopeName.value = "";
    scopeBooks.value = [];
  });
}

/** The scope being changed in place (its name and books): one at a time. Books left as they were keep the scope's own
 *  definition (one a version up to 0.8.2 imported from a file is not the window's list of books). */
const editingScope = ref<number | null>(null);
const scopeRename = ref("");
const scopeRebooks = ref<number[]>([]);
let scopeBooksBefore: number[] = [];
const scopeRenameInput = ref<HTMLInputElement[]>([]);
function bookIds(definition: string): number[] {
  try {
    return (JSON.parse(definition) as { books?: number[] }).books ?? [];
  } catch {
    return [];
  }
}
function editScope(s: Schemas["UserScope"]): void {
  editingScope.value = s.id;
  scopeRename.value = s.name;
  scopeBooksBefore = bookIds(s.definition);
  scopeRebooks.value = [...scopeBooksBefore];
  void nextTick(() => scopeRenameInput.value[0]?.focus());
}
function cancelScope(): void {
  editingScope.value = null;
}
/** Escape cancels the change, except in the open book list, where it only closes the list. */
function escapeScope(e: KeyboardEvent): void {
  if ((e.target as Element | null)?.closest("[popover]")) return;
  e.preventDefault();
  cancelScope();
}
/** Its own name is allowed; another scope's is said as it is typed, as the new scope's form does. */
const scopeRenameTaken = computed(() => {
  const name = scopeRename.value.trim();
  const own = data.value.scopes.find((s) => s.id === editingScope.value);
  if (name === "" || own === undefined || name === own.name.trim()) return false;
  return data.value.scopes.some((s) => s.id !== own.id && s.name.trim() === name);
});
async function saveScope(): Promise<void> {
  const own = data.value.scopes.find((s) => s.id === editingScope.value);
  const name = scopeRename.value.trim();
  if (own === undefined || name === "" || scopeRenameTaken.value) return;
  const same = scopeRebooks.value.length === scopeBooksBefore.length && scopeRebooks.value.every((b) => scopeBooksBefore.includes(b));
  const change = same
    ? { id: own.id, name, book_kind: own.book_kind, definition: own.definition }
    : { id: own.id, name, book_kind: 0, definition: JSON.stringify({ books: scopeRebooks.value }) };
  await write(() => post("/v1/user/scopes/update", change), cancelScope);
}

/** Where the backup was saved; the file chosen to be restored, until the person confirms it (backup.ts). */
const savedAt = ref<string | null>(null);
const offered = ref<Backup | null>(null);
const asking = computed({ get: () => offered.value !== null, set: () => (offered.value = null) });
const working = ref(false);
const fileInput = ref<HTMLInputElement | null>(null);
/** One of them at a time. */
async function alone(work: () => Promise<void>): Promise<void> {
  if (working.value) return;
  working.value = true;
  savedAt.value = null;
  await write(work);
  working.value = false;
}
const saveBackup = (): Promise<void> => alone(async () => {
  savedAt.value = await saveFile(fileName(), JSON.stringify(await backupNow()));
});
async function chosen(e: Event): Promise<void> {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  clearError();
  if (file) offered.value = (await guarded(async () => readBackup(await file.text()))) ?? null;
  // the same file can be chosen again
  input.value = "";
}
async function restore(): Promise<void> {
  const b = offered.value;
  offered.value = null;
  if (b !== null) await alone(() => restoreBackup(b));
}

function edit(c: Schemas["UserComment"]): void {
  editing.value = c;
  dialog.value = true;
}

function booksOf(definition: string): string {
  return bookIds(definition)
    .map((i) => books.value.find((b) => b.book_id === i)?.title ?? `#${ar(i)}`)
    .join("، ");
}

onMounted(async () => {
  if (app.status.user_newer) return;
  await Promise.all([reload(), guarded(() => get("/v1/book-categories/{root}/books", { root: 2 })).then((b) => (books.value = b ?? []))]);
});
</script>

<template>
  <section
    class="page"
    data-robotframework-id="comments-screen"
  >
    <div class="page-head">
      <h2>التعليقات والمجالات</h2>
    </div>
    <p
      v-if="app.status.user_newer"
      class="empty"
      data-robotframework-id="comments-newer"
    >
      <i class="pi pi-lock" />
      {{ USER_NEWER }}
    </p>
    <PillBar
      v-if="!app.status.user_newer"
      v-model="tab"
      :items="tabs"
    />
    <div
      v-if="!app.status.user_newer"
      class="panels"
    >
      <template v-if="tab === 'comments'">
        <div class="split layout">
          <aside class="cats card">
            <h3>التصنيفات</h3>
            <ul data-robotframework-id="comments-categories">
              <li>
                <a
                  href="#"
                  :class="{ on: category === null }"
                  @click.prevent="pickCategory(null)"
                >كل التعليقات <span class="n num">{{ num(data.comments.length) }}</span></a>
              </li>
              <li
                v-for="{ cat: c, depth } in tree"
                :key="c.id"
                :style="{ paddingInlineStart: depth * 1.1 + 'rem' }"
                :data-depth="depth"
                :data-robotframework-id="'comments-category-row-' + c.id"
              >
                <form
                  v-if="editingCategory === c.id"
                  class="cat-edit"
                  data-robotframework-id="comments-category-form"
                  @submit.prevent="saveCategory"
                  @keydown.esc.prevent="cancelCategory"
                >
                  <input
                    ref="renameInput"
                    v-model="renameTo"
                    class="field"
                    aria-label="اسم التصنيف"
                    data-robotframework-id="comments-category-rename"
                  >
                  <label class="under">
                    <span>تحت</span>
                    <OptionPicker
                      v-model="moveTo"
                      :options="[{ value: null, label: 'في الأعلى' }, ...moveTargets.map((t) => ({ value: t.cat.id, label: t.cat.name, depth: t.depth }))]"
                      label="ضع التصنيف تحت"
                      ids="comments-category-parent"
                    />
                  </label>
                  <p
                    v-if="renameTaken"
                    class="muted taken"
                    data-robotframework-id="comments-category-rename-taken"
                  >
                    يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.
                  </p>
                  <div class="cat-edit-actions">
                    <button
                      type="submit"
                      class="btn btn-small"
                      data-robotframework-id="comments-category-save"
                      :disabled="renameTo.trim() === '' || renameTaken"
                    >
                      <i class="pi pi-check" />
                      حفظ
                    </button>
                    <button
                      type="button"
                      class="btn btn-secondary btn-text btn-small"
                      data-robotframework-id="comments-category-cancel"
                      @click="cancelCategory"
                    >
                      إلغاء
                    </button>
                  </div>
                </form>
                <template v-else>
                  <a
                    href="#"
                    :class="{ on: category === c.id }"
                    :data-robotframework-id="'comments-category-' + c.id"
                    @click.prevent="pickCategory(c.id)"
                  >{{ c.name }} <span class="n num">{{ num(counts.get(c.id) ?? 0) }}</span></a>
                  <button
                    type="button"
                    class="btn btn-icon btn-secondary btn-text btn-small"
                    aria-label="تعديل التصنيف أو نقله"
                    title="تعديل التصنيف أو نقله"
                    :data-robotframework-id="'comments-category-edit-' + c.id"
                    @click="editCategory(c)"
                  >
                    <i class="pi pi-pencil" />
                  </button>
                  <ConfirmButton
                    title="حذف التصنيف مع تعليقاته"
                    :data-robotframework-id="'comments-category-delete-' + c.id"
                    @confirm="removeCategory(c.id)"
                  />
                </template>
              </li>
            </ul>
            <form
              class="add"
              @submit.prevent="newCategory"
            >
              <input
                v-model="categoryName"
                class="field"
                data-robotframework-id="comments-category-name"
                placeholder="تصنيف جديد"
                aria-label="تصنيف جديد"
              >
              <button
                type="submit"
                class="btn btn-icon"
                aria-label="إضافة تصنيف"
                title="إضافة تصنيف"
                data-robotframework-id="comments-category-add"
                :disabled="categoryName.trim() === '' || categoryTaken"
              >
                <i class="pi pi-plus" />
              </button>
            </form>
            <p
              v-if="categoryTaken"
              class="muted taken"
              data-robotframework-id="comments-category-taken"
            >
              يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.
            </p>
          </aside>
          <div class="list">
            <div class="list-head">
              <input
                ref="commentsTop"
                v-model="filter"
                v-escape-clears
                class="field find"
                placeholder="ابحث في تعليقاتك…"
                aria-label="ابحث في تعليقاتك"
              >
              <CategorySheet
                v-if="category !== null && inCategory.length > 0"
                :title="shownCategory"
                :comments="inCategory"
              />
            </div>
            <NoMatch
              v-if="visible.length === 0 && inCategory.length > 0"
              :query="filter"
            />
            <p
              v-else-if="visible.length === 0"
              class="empty"
            >
              <i class="pi pi-comments" />
              لا تعليقات هنا بعد. افتح حديثًا في القارئ واضغط «تعليق» لتكتب ملاحظتك عليه.
            </p>
            <article
              v-for="c in pageOf(visible, commentsPager)"
              :key="c.id"
              class="card comment"
              data-robotframework-id="comments-comment"
            >
              <header>
                <ReferenceLink
                  class="title"
                  :node="c.node_id"
                  :book="cites[c.node_id]?.book"
                  :number="cites[c.node_id]?.number"
                  data-robotframework-id="comments-ref"
                >
                  {{ c.label || refLine(c.node_id) || "#" + ar(c.node_id) }}
                </ReferenceLink>
                <span
                  v-if="c.label"
                  class="muted ref"
                >{{ refLine(c.node_id) }}</span>
                <span class="spacer" />
                <button
                  type="button"
                  class="btn btn-icon btn-secondary btn-text btn-small"
                  aria-label="تعديل"
                  title="تعديل"
                  data-robotframework-id="comments-edit"
                  @click="edit(c)"
                >
                  <i class="pi pi-pencil" />
                </button>
                <ConfirmButton
                  title="حذف التعليق"
                  data-robotframework-id="comments-delete"
                  @confirm="removeComment(c.id)"
                />
              </header>
              <p
                v-if="c.body.trim() !== ''"
                class="body"
              >
                {{ c.body }}
              </p>
            </article>
            <ListPager
              v-model:page="commentsPager.page.value"
              :total="visible.length"
              :top="commentsTop"
              label="صفحات التعليقات"
              data-robotframework-id="comments-pager"
            />
          </div>
        </div>
      </template>
      <template v-else-if="tab === 'scopes'">
        <p class="muted">
          المجال مجموعة كتب مسمّاة تحصر بها البحث النصي.
        </p>
        <ul
          class="scopes"
          data-robotframework-id="comments-scopes"
        >
          <li
            v-for="s in data.scopes"
            :key="s.id"
            class="card"
            :data-robotframework-id="'comments-scope-' + s.id"
          >
            <form
              v-if="editingScope === s.id"
              class="add scope scope-edit"
              data-robotframework-id="comments-scope-form"
              @submit.prevent="saveScope"
              @keydown.esc="escapeScope"
            >
              <input
                ref="scopeRenameInput"
                v-model="scopeRename"
                class="field"
                aria-label="اسم المجال"
                data-robotframework-id="comments-scope-rename"
              >
              <BookPicker
                v-model="scopeRebooks"
                :options="books"
                placeholder="اختر الكتب"
                class="books"
                data-robotframework-id="comments-scope-rebooks"
              />
              <button
                type="submit"
                class="btn"
                data-robotframework-id="comments-scope-save"
                :disabled="scopeRename.trim() === '' || scopeRenameTaken"
              >
                <i class="pi pi-check" />
                حفظ
              </button>
              <button
                type="button"
                class="btn btn-secondary btn-text"
                data-robotframework-id="comments-scope-cancel"
                @click="cancelScope"
              >
                إلغاء
              </button>
              <p
                v-if="scopeRenameTaken"
                class="muted taken"
                data-robotframework-id="comments-scope-rename-taken"
              >
                يوجد مجال بهذا الاسم؛ اختر اسمًا آخر.
              </p>
            </form>
            <template v-else>
              <div>
                <strong>{{ s.name }}</strong>
                <span
                  class="muted"
                  :data-robotframework-id="'comments-scope-books-' + s.id"
                >{{ ` ${booksOf(s.definition)}` }}</span>
              </div>
              <span class="actions">
                <button
                  type="button"
                  class="btn btn-icon btn-secondary btn-text btn-small"
                  aria-label="تعديل المجال"
                  title="تعديل المجال"
                  :data-robotframework-id="'comments-scope-edit-' + s.id"
                  @click="editScope(s)"
                >
                  <i class="pi pi-pencil" />
                </button>
                <ConfirmButton
                  title="حذف المجال"
                  :data-robotframework-id="'comments-scope-delete-' + s.id"
                  @confirm="removeScope(s.id)"
                />
              </span>
            </template>
          </li>
        </ul>
        <form
          class="add scope"
          @submit.prevent="newScope"
        >
          <input
            v-model="scopeName"
            class="field"
            data-robotframework-id="comments-scope-name"
            placeholder="اسم المجال"
            aria-label="اسم المجال"
          >
          <BookPicker
            v-model="scopeBooks"
            :options="books"
            placeholder="اختر الكتب"
            class="books"
            data-robotframework-id="comments-scope-books"
          />
          <button
            type="submit"
            class="btn"
            data-robotframework-id="comments-scope-add"
            :disabled="scopeName.trim() === '' || scopeTaken"
          >
            <i class="pi pi-plus" />
            إضافة مجال
          </button>
        </form>
        <p
          v-if="scopeTaken"
          class="muted"
          data-robotframework-id="comments-scope-taken"
        >
          يوجد مجال بهذا الاسم؛ اختر اسمًا آخر.
        </p>
      </template>
      <template v-else>
        <p class="muted">
          النسخة ملف واحد فيه تعليقاتك وتصنيفاتها ومجالاتك وإعداداتك ومواضع القراءة وعمليات البحث السابقة.
        </p>
        <div class="add">
          <button
            type="button"
            class="btn"
            data-robotframework-id="backup-save"
            :disabled="working"
            @click="saveBackup"
          >
            <i class="pi pi-download" />
            حفظ نسخة احتياطية
          </button>
          <button
            type="button"
            class="btn btn-outlined"
            data-robotframework-id="backup-open"
            :disabled="working"
            @click="fileInput?.click()"
          >
            <i class="pi pi-upload" />
            استعادة نسخة
          </button>
          <input
            ref="fileInput"
            type="file"
            hidden
            accept=".json,application/json"
            aria-label="ملف النسخة الاحتياطية"
            data-robotframework-id="backup-file"
            @change="chosen"
          >
        </div>
        <p
          v-if="savedAt !== null"
          role="status"
          data-robotframework-id="backup-saved"
        >
          <template v-if="savedAt">
            حُفظت النسخة في: <bdi
              class="path"
              dir="ltr"
            >{{ savedAt }}</bdi>
          </template>
          <template v-else>
            حُفظت النسخة.
          </template>
        </p>
        <div
          v-if="restored"
          role="status"
          data-robotframework-id="backup-restored"
        >
          <p>
            {{ restored.before ? "استُعيدت النسخة." : "عادت بياناتك كما كانت قبل الاستعادة." }}
            <button
              v-if="restored.before"
              type="button"
              class="btn btn-outlined btn-small"
              data-robotframework-id="backup-undo"
              :disabled="working"
              @click="alone(undoRestore)"
            >
              <i class="pi pi-undo" />
              تراجع
            </button>
          </p>
          <!-- on Android nobody can open the app's own folder: its path would help no one -->
          <p
            v-if="ANDROID && restored.before"
            class="muted"
            data-robotframework-id="backup-undo-until"
          >
            لك أن تتراجع ما لم تغلق البرنامج.
          </p>
          <p
            v-if="!ANDROID"
            class="muted"
          >
            {{ restored.before ? "بياناتك السابقة محفوظة في:" : "وما استُعيد محفوظ في:" }} <bdi
              class="path"
              dir="ltr"
            >{{ restored.kept }}</bdi>
          </p>
        </div>
      </template>
    </div>
    <CommentDialog
      v-model:visible="dialog"
      :node="editing?.node_id ?? 0"
      :comment="editing"
      @saved="reload"
    />
    <ModalDialog
      v-model:visible="asking"
      header="استعادة نسخة"
      width="30rem"
    >
      <div
        v-if="offered"
        data-robotframework-id="backup-ask"
      >
        <p>
          {{ offered.saved_at ? `نسخة محفوظة يوم ${ar(dayOf(offered.saved_at))}` : "نسخة لا يُعرف تاريخها" }}، فيها:
        </p>
        <ul class="holds">
          <li>التعليقات: <b class="num">{{ num(offered.comments.length) }}</b></li>
          <li>التصنيفات: <b class="num">{{ num(offered.categories.length) }}</b></li>
          <li>المجالات: <b class="num">{{ num(offered.scopes.length) }}</b></li>
          <li>{{ offered.window ? "الإعدادات ومواضع القراءة وعمليات البحث السابقة" : "ليس فيها إعدادات ولا مواضع قراءة، فتبقى هذه كما هي الآن" }}</li>
        </ul>
        <p>تحل هذه النسخة محل بياناتك الحالية كلها.</p>
        <div class="add">
          <button
            type="button"
            class="btn"
            data-robotframework-id="backup-restore"
            @click="restore"
          >
            استعد النسخة
          </button>
          <button
            type="button"
            class="btn btn-secondary"
            data-robotframework-id="backup-cancel"
            @click="offered = null"
          >
            إلغاء
          </button>
        </div>
      </div>
    </ModalDialog>
  </section>
</template>

<style scoped>
.holds {
  margin: 0.4rem 0;
  padding-inline-start: 1.2rem;
  line-height: 1.9;
}
.path {
  overflow-wrap: anywhere;
}
.panels {
  background: transparent;
  padding-inline: 0;
}
.layout {
  --list: 17rem;
}
.cats {
  padding: 0.9rem;
}
.cats h3 {
  font-size: 1rem;
  margin-bottom: 0.5rem;
}
.cats ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
.cats li {
  display: flex;
  align-items: center;
}
.cats li > a {
  flex: 1;
  padding: 0.4rem 0.6rem;
  border-radius: 6px;
  color: var(--text);
}
.cats li > a.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
.n {
  font-size: 0.8rem;
  margin-inline-start: 0.4rem;
  padding: 0 0.45rem;
  border-radius: 999px;
  background: var(--surface-2);
}
.add {
  display: flex;
  gap: 0.4rem;
  margin-top: 0.7rem;
  flex-wrap: wrap;
}
.add input {
  flex: 1;
  min-width: min(10rem, 100%);
}
.taken {
  margin: 0.4rem 0 0;
  font-size: 0.9rem;
}
.list-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.8rem;
}
.find {
  flex: 1 1 14rem;
  /* a field has a least width of its own, more than a narrow column with a large letter */
  min-width: 0;
  max-width: 26rem;
}
.comment {
  padding: 0.7rem 1.1rem;
  margin-bottom: 0.7rem;
}
.comment header {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
.comment .spacer {
  flex: 1;
}
.comment .body {
  margin: 0.3rem 0 0;
  white-space: pre-wrap;
  line-height: 1.9;
}
.ref {
  font-size: 0.85rem;
}
/* the commented text (ReferenceLink.vue): its text in the card on hover, in a new tab on a click */
.comment .title {
  color: var(--accent);
}
.scopes {
  list-style: none;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.scopes li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7rem;
  padding: 0.6rem 1rem;
}
.scope .books {
  min-width: min(18rem, 100%);
}
.scope-edit {
  flex: 1;
  margin-top: 0;
  align-items: center;
}
.scope-edit .taken {
  flex-basis: 100%;
}
.scopes .actions {
  display: flex;
  align-items: center;
}
.cat-edit {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
  padding: 0.4rem 0;
}
.cat-edit .under {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  font-size: 0.9rem;
  color: var(--muted);
}
.cat-edit .under .option-picker {
  flex: 1;
  min-width: 0;
}
.cat-edit-actions {
  display: flex;
  gap: 0.4rem;
}
</style>
