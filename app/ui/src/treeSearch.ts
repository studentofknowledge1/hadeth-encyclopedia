// The search inside a tree (`GET /v1/trees/{tree}/search`): what is typed is looked for in every level, each item found
// shown with where it is (SectionField.vue over SectionHits.vue). One way for المعاجم والفهارس (ReferenceTree.vue) and
// المواضيع (SubjectsScreen.vue), kept in the tab's step.
import { computed, ref, watch, type ComputedRef, type Ref } from "vue";
import { get, type Params, type Schemas } from "./api";
import { latest } from "./latest";
import { keptFilter } from "./listState";
import { PAGE_SIZE } from "./pager";
import { ar } from "./prefs";
import type { Named, SectionHit } from "./screens/SectionHits.vue";
import { guarded } from "./store";
import { tabState } from "./tabs";

export type TreeName = Params<"/v1/trees/{tree}/children">["tree"];
export type Found = Schemas["TreeHits"];

/** The pause in the typing after which the tree is looked in. */
const PAUSE = 120;

export const named = (s: { id: number; label: string | null; rawy_id: number | null }): Named => ({ label: (s.label ?? "").trim() || `#${ar(s.id)}`, narrator: s.rawy_id });

export interface TreeSearch {
  filter: Ref<string>;
  /** what the field's text is set by as the person types: what is found is shown, from its first page */
  typed: (text: string) => void;
  /** while something is typed: what was found, or the tree opened at the one picked */
  shows: Ref<"hits" | "tree">;
  page: Ref<number>;
  found: Ref<Found | null>;
  looking: Ref<boolean>;
  /** what was found is shown now */
  listed: ComputedRef<boolean>;
  hits: ComputedRef<SectionHit[]>;
  /** the one the arrows chose */
  active: Ref<number>;
  move: (by: 1 | -1) => void;
  /** looks for what is typed; what was found before stays until the answer */
  look: () => Promise<void>;
}

/** `keys`: the name of what is kept in the tab's step. `carry`: a new step keeps what was typed. `root`: the tree's one
 *  root, its title, which is said in no path. `restart`: once the field is emptied. */
export function useTreeSearch(
  tree: () => TreeName,
  keys: string,
  { carry = false, root, restart }: { carry?: boolean; root: () => number | undefined; restart?: () => void },
): TreeSearch {
  const shows = tabState<"hits" | "tree">(`${keys}.shows`, "hits");
  const page = tabState<number>(`${keys}.page`, 1);
  const filter = keptFilter(`${keys}.filter`, { carry, restart });
  const found = ref<Found | null>(null);
  const active = ref(0);
  const looking = ref(false);
  const looks = latest();
  let pause: ReturnType<typeof setTimeout> | undefined;

  async function look(): Promise<void> {
    clearTimeout(pause);
    const ticket = looks();
    looking.value = true;
    const v = await guarded(() => get("/v1/trees/{tree}/search", { tree: tree(), q: filter.value, offset: (page.value - 1) * PAGE_SIZE, limit: PAGE_SIZE }));
    if (!ticket()) return;
    looking.value = false;
    found.value = v ?? null;
    active.value = 0;
  }
  function typed(text: string): void {
    filter.value = text;
    if (text.trim() === "") return;
    shows.value = "hits";
    page.value = 1;
  }
  // typed, or another step's
  watch(filter, (text) => {
    clearTimeout(pause);
    looks();
    if (text.trim() === "") {
      found.value = null;
      looking.value = false;
    } else pause = setTimeout(() => void look(), PAUSE);
  });
  watch(page, () => {
    if (filter.value.trim() !== "" && found.value !== null) void look();
  });

  const listed = computed(() => filter.value.trim() !== "" && shows.value === "hits");
  const hits = computed<SectionHit[]>(() =>
    (found.value?.hits ?? []).map((h) => ({ ...named(h.item), key: h.item.id, above: h.above.filter((a) => a.id !== root()).map(named) })),
  );
  function move(by: 1 | -1): void {
    const n = hits.value.length;
    if (n === 0) return;
    if (!listed.value) shows.value = "hits";
    else active.value = (active.value + by + n) % n;
  }
  return { filter, typed, shows, page, found, looking, listed, hits, active, move, look };
}
