<script setup lang="ts">
import ModalDialog from "./ModalDialog.vue";
import OptionPicker from "./OptionPicker.vue";
import { computed, ref, watch } from "vue";
import { ApiError, get, post, type Schemas } from "../api";
import { clearError, guarded } from "../store";
import { treeOrder } from "../categories";

/** Adds a comment to a text (or puts the text in a category alone, the comment left empty) (`node`), or edits `comment` (its category too: the comment moves). Categories are created
 *  here when none fits. */
const props = defineProps<{ visible: boolean; node: number; title?: string; comment?: Schemas["UserComment"] | null }>();
const emit = defineEmits<{ "update:visible": [value: boolean]; saved: [] }>();

const categories = ref<Schemas["UserCategory"][]>([]);
const category = ref<number | null>(null);
const label = ref("");
const body = ref("");
const newCategory = ref("");
/** A name the API refused as in use (`name_taken`) when the list did not show it. */
const refusedName = ref<string | null>(null);
/** A new category's name is its own: one in use is said as it is typed and not sent, the name kept to be changed. */
const newTaken = computed(() => {
  const name = newCategory.value.trim();
  return name !== "" && (name === refusedName.value || categories.value.some((c) => c.name.trim() === name));
});

const editing = computed(() => props.comment !== undefined && props.comment !== null);
/** The categories as a tree, each under its parent, as the comments screen lists them. */
const tree = computed(() => treeOrder(categories.value));

watch(
  () => props.visible,
  async (open) => {
    if (!open) return;
    // the fields first: what the person types while the categories load is not written over
    const c = props.comment;
    label.value = c?.label ?? props.title ?? "";
    body.value = c?.body ?? "";
    newCategory.value = "";
    refusedName.value = null;
    category.value = null;
    categories.value = (await guarded(() => get("/v1/user/categories"))) ?? [];
    category.value ??= c?.category_id ?? categories.value[0]?.id ?? null;
  },
  { immediate: true },
);

/** Saves, and closes only when it worked: a failed save keeps the dialog open with the text typed, and the error shown.
 * A new category is made once: when the comment then fails, the next try puts it in that category. */
async function save(): Promise<void> {
  clearError();
  let target = category.value;
  const fresh = newCategory.value.trim();
  if (fresh !== "") {
    if (newTaken.value) return;
    const made = (
      await guarded(async () => {
        try {
          return await post("/v1/user/categories", { parent: null, name: fresh });
        } catch (e) {
          if (!(e instanceof ApiError && e.code === "name_taken")) throw e;
          refusedName.value = fresh;
          return undefined;
        }
      })
    )?.id;
    if (made === undefined) return;
    target = made;
    categories.value = [...categories.value, { id: made, parent_id: null, name: fresh, source_id: null }];
    category.value = made;
    newCategory.value = "";
  }
  if (target === null) return;
  const c = props.comment;
  const done = c
    ? await guarded(() => post("/v1/user/comments/update", { id: c.id, category: target, label: label.value, body: body.value }))
    : await guarded(() => post("/v1/user/comments", { category: target, node_id: props.node, label: label.value, body: body.value }));
  if (done === undefined) return;
  emit("update:visible", false);
  emit("saved");
}
</script>

<template>
  <ModalDialog
    :visible="visible"
    :header="editing ? 'تعديل التعليق' : 'تعليق جديد'"
    width="34rem"
    data-robotframework-id="comments-dialog"
    @update:visible="emit('update:visible', $event)"
  >
    <form
      class="form"
      @submit.prevent="save"
    >
      <span class="name">التصنيف</span>
      <OptionPicker
        v-model="category"
        :options="tree.map((p) => ({ value: p.cat.id, label: p.cat.name, depth: p.depth }))"
        label="التصنيف"
        placeholder="اختر تصنيفًا"
        :disabled="newCategory.trim() !== ''"
        ids="comments-category-pick"
      />
      <input
        v-model="newCategory"
        class="field"
        placeholder="أو أنشئ تصنيفًا جديدًا"
        data-robotframework-id="comments-category-new"
      >
      <p
        v-if="newTaken"
        class="taken"
        data-robotframework-id="comments-category-new-taken"
      >
        يوجد تصنيف بهذا الاسم؛ اختر اسمًا آخر.
      </p>
      <label for="comment-label">العنوان</label>
      <input
        id="comment-label"
        v-model="label"
        class="field"
        data-robotframework-id="comments-label"
      >
      <label for="comment-body">التعليق</label>
      <textarea
        id="comment-body"
        v-model="body"
        class="field"
        rows="6"
        autofocus
        data-robotframework-id="comments-body"
      />
      <div class="actions">
        <button
          type="submit"
          class="btn"
          data-robotframework-id="comments-save"
          :disabled="(category === null && newCategory.trim() === '') || newTaken"
        >
          <i class="pi pi-check" />
          حفظ
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-text"
          @click="emit('update:visible', false)"
        >
          إلغاء
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.form {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.form label,
.form .name {
  color: var(--muted);
  font-size: 0.9rem;
  margin-top: 0.4rem;
}
.taken {
  margin: 0;
  color: var(--muted);
  font-size: 0.9rem;
}
.actions {
  display: flex;
  gap: 0.5rem;
  margin-top: 0.8rem;
}
</style>
