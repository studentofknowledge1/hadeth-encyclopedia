// The window of a phone, told by its size and never by the system: a tablet, or a small window on a computer, is none.
// Upright it is narrow, sideways it is low: each screen says what it does with either.
import { ref } from "vue";

/** No wider than this: a phone held upright. The width of the styles' `@media (max-width: 36rem)`. */
const NARROW = 576;
/** No higher than this: a phone held sideways (a tablet of 8 inches has some 520 left of its 600). */
const LOW = 480;

export const narrow = ref(false);
/** The class `low` of the shell too (App.vue), for the styles. */
export const low = ref(false);

/** The window's width, and the most of its height seen at it: the keyboard on the screen makes a window lower for a while,
 *  never wider, and the bars must not jump under the box written in. */
let width = 0;
let tallest = 0;

function measure(): void {
  if (window.innerWidth !== width) {
    width = window.innerWidth;
    tallest = 0;
  }
  tallest = Math.max(tallest, window.innerHeight);
  narrow.value = width <= NARROW;
  low.value = tallest <= LOW;
}

/** Follows the window's size; the answer stops it. */
export function watchSize(): () => void {
  measure();
  window.addEventListener("resize", measure);
  return () => window.removeEventListener("resize", measure);
}
