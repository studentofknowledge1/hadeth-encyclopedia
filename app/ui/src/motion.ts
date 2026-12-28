// Movement is for who wants it: a system that asks for less of it gets none.
export const smooth = (): ScrollBehavior => (matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth");
