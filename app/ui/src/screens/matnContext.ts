// What the parts of the tree of the texts share (TakhreejScreen.vue gives it; MatnStem.vue and MatnRow.vue read it): the
// data of the takhreej, the text the others are compared with, and what the person has done in the tree.
import type { ComputedRef, InjectionKey, Ref, ShallowRef } from "vue";
import type { ChainTree, TreeNarrator } from "../chaintree";
import type { Part, Word } from "../matnDiff";
import type { Narration } from "../takhreej";

export interface MatnContext {
  tree: ShallowRef<ChainTree | null>;
  people: ComputedRef<Map<number, TreeNarrator>>;
  madars: ComputedRef<Set<number>>;
  /** how many columns of balls */
  levels: ComputedRef<number>;
  narrations: ComputedRef<Map<number, Narration>>;
  /** the markup of the texts read so far */
  texts: ShallowRef<Map<number, string | null>>;
  /** the hadith the tree is of */
  own: ComputedRef<number>;
  /** the narration the others are compared with, its matn, and the part of it drawn */
  base: ComputedRef<number>;
  baseWords: ComputedRef<Word[] | null>;
  basePart: ComputedRef<Part | null>;
  /** how the data says a narration's text stands to that one («بمثله مختصرا.») */
  notes: ShallowRef<Map<number, string>>;
  /** long texts drawn whole: all of them, or those unfolded one by one */
  whole: Ref<boolean>;
  unfolded: Ref<number[]>;
  /** the rows near the view, by their keys: the others wait undrawn */
  near: Set<string>;
  watchRow: (el: HTMLElement) => () => void;
  opened: (id: number) => boolean;
  open: (id: number) => void;
  compareWith: (id: number) => void;
  unfold: (id: number) => void;
  /** to the row that has the narration's text */
  toText: (id: number) => void;
}

export const MATNS: InjectionKey<MatnContext> = Symbol("matns");
