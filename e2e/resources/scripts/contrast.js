// Every text and sign on the screen shown with the ground it is really drawn on, for resources/libraries/Colours.py: the
// colours computed, the grounds of all that is around it laid one over the other, the opacity counted. What is disabled
// is told apart: it is meant to be faint.
(() => {
  const read = (value) => {
    const n = (value.match(/-?[\d.]+(e-?\d+)?/g) ?? []).map(Number);
    if (value === "transparent" || n.length < 3) return [0, 0, 0, 0];
    const [r, g, b] = value.startsWith("color(") ? n.slice(0, 3).map((v) => v * 255) : n;
    return [r, g, b, n[3] ?? 1];
  };
  const over = (top, under, alpha = 1) => {
    const a = top[3] * alpha;
    return [0, 1, 2].map((i) => top[i] * a + under[i] * (1 - a)).concat(1);
  };
  const luminance = (c) => {
    const [r, g, b] = c.slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a, b) => {
    const [x, y] = [luminance(a), luminance(b)];
    return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
  };
  const hex = (c) => "#" + c.slice(0, 3).map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");

  /** The ground an element's own content stands on, and how much of that content is seen: from the page inwards. An open
   *  popover or dialog is over the page, on its own ground. */
  const grounds = new Map();
  const groundOf = (el) => {
    if (el === null) return { ground: [255, 255, 255, 1], seen: 1 };
    const known = grounds.get(el);
    if (known !== undefined) return known;
    const { ground, seen } = groundOf(el.parentElement);
    const style = getComputedStyle(el);
    const now = seen * Number(style.opacity);
    const made = { ground: over(read(style.backgroundColor), ground, now), seen: now };
    grounds.set(el, made);
    return made;
  };
  const shown = (el) => {
    if (!el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  };
  const place = (el) => {
    const id = el.closest("[data-robotframework-id]")?.getAttribute("data-robotframework-id") ?? "";
    const classes = [...el.classList].slice(0, 3).map((c) => `.${c}`).join("");
    return `${id.replace(/\d+/g, "N")} | ${el.tagName.toLowerCase()}${classes}`;
  };

  window.talibContrast = () => {
    grounds.clear();
    const found = new Map();
    const look = (el, what, colour, text) => {
      if (el.closest(":disabled, [aria-disabled=true]") !== null) return;
      const { ground, seen } = groundOf(el);
      const drawn = over(read(colour), ground, seen);
      const key = `${what} ${place(el)} ${hex(drawn)} ${hex(ground)}`;
      const by = contrast(drawn, ground);
      if (!found.has(key)) found.set(key, { what, place: place(el), colour: hex(drawn), ground: hex(ground), by, text: text.trim().slice(0, 40) });
    };
    const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (texts.nextNode()) {
      const el = texts.currentNode.parentElement;
      if (texts.currentNode.data.trim() === "" || el === null || el.closest("script, style, option, .gdot") !== null || !shown(el)) continue;
      look(el, "text", getComputedStyle(el).color, texts.currentNode.data);
    }
    for (const el of document.querySelectorAll(".pi")) if (shown(el)) look(el, "sign", getComputedStyle(el).color, "");
    for (const el of document.querySelectorAll("input.field, select.field, textarea.field")) {
      if (!shown(el)) continue;
      look(el, "text", getComputedStyle(el).color, el.value || "");
      const edge = getComputedStyle(el).borderTopColor;
      // the edge is between the field and what is around it: seen against the nearer of the two
      const { ground } = groundOf(el.parentElement);
      const by = Math.min(contrast(read(edge), ground), contrast(read(edge), groundOf(el).ground));
      found.set(`edge ${place(el)}`, { what: "edge", place: place(el), colour: hex(read(edge)), ground: hex(ground), by, text: "" });
    }
    return [...found.values()].sort((a, b) => a.by - b.by);
  };

  /** The page as it is printed, drawn on the screen: the rules of a printed page in the place of the screen's. */
  window.talibAsPrinted = () => {
    const turn = (rules) => {
      for (const rule of rules) {
        if (!(rule instanceof CSSMediaRule)) continue;
        if (rule.media.mediaText === "print") rule.media.mediaText = "all";
        else if (rule.media.mediaText === "screen") rule.media.mediaText = "print";
        turn(rule.cssRules);
      }
    };
    for (const sheet of document.styleSheets) turn(sheet.cssRules);
  };
})();
