// The row of a list under the keyboard that the pointer is on: the pointer moves it only by moving itself.
import type { Ref } from "vue";
import { pointerAt } from "./still";

/** `still`: the list was typed in or walked with the arrows; `pointed`: the webview tells of a pointer over row `i`. */
export function pointedRows(active: Ref<number>): { still: () => void; pointed: (e: MouseEvent, i: number) => void } {
  /** Where the pointer was as the list was typed in or walked with the arrows, until it moves (`null`): the webview tells
   *  of a move after each new layout too, and the row that comes under a pointer at rest is not pointed at. Not known
   *  (`undefined`): the first place told of is where it rests. */
  let rest: { x: number; y: number } | null | undefined = null;
  return {
    still: () => (rest = pointerAt()),
    pointed: (e, i) => {
      if (rest !== null) {
        rest ??= { x: e.clientX, y: e.clientY };
        if (rest.x === e.clientX && rest.y === e.clientY) return;
        rest = null;
      }
      active.value = i;
    },
  };
}
