// The side menu (موسوعة طالب الحديث and the sections) folds to a rail of icons once the person starts working, so that
// the screens get its width. It starts open, as the way into the sections, and stays open while the person goes from one
// section to another in it: only work in the page folds it (work.ts). Its toggle opens it for a look, folded again by the
// next work; folded by hand it starts folded from then on (prefs.nav). A window too narrow for it folds it too, unless
// it was opened by hand. It does not open on hover: passing the pointer over the right edge, where the reading starts,
// would cover the text.
import { computed, reactive } from "vue";
import { prefs } from "./prefs";
import { anchorInView, holdStill } from "./still";
import { foldsAtWork } from "./work";

/** The width below which the menu is folded unless opened by hand (the narrow window of before). */
const NARROW = "(max-width: 62rem)";

const state = reactive({ working: false, narrow: false, opened: false, asked: 0 });

/** The menu shows its icons only. */
export const navFolded = computed(
  () => !state.opened && (prefs.nav === "rail" || state.working || state.narrow),
);

/** The menu folds once the person works anywhere but in it, also when it was opened by hand for a look. */
export const navFoldsAtWork = (nav: () => Element | null): (() => void) =>
  foldsAtWork({
    over: (on) => nav()?.contains(on) !== true,
    open: () => !navFolded.value,
    asked: () => state.asked,
    fold: () => {
      state.working = true;
      state.opened = false;
    },
  });

/** The toggle: opens the menu folded until the next work; folds the one open, from the next start on too. */
export function toggleNav(): void {
  void holdStill(anchorInView(), () => {
    if (navFolded.value) {
      state.opened = true;
      state.asked++;
      prefs.nav = "auto";
    } else {
      state.opened = false;
      state.working = true;
      prefs.nav = "rail";
    }
  });
}

/** Follows the window's width. */
export function watchWidth(): void {
  try {
    const m = window.matchMedia(NARROW);
    state.narrow = m.matches;
    m.addEventListener("change", (e) => (state.narrow = e.matches));
  } catch {
    /* no media queries: the width is not followed */
  }
}
