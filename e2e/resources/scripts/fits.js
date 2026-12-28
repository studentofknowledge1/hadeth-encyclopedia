// The detector of texts that do not fit the box they are drawn in.
// Run in the app's window by e2e/resources/libraries/Fits.py; answers the faults of the screen shown, each with its kind:
//   side      a text cut at its right or left, with nothing that shows it
//   ellipsis  a text cut with «…» whose whole is told nowhere (no `title` holds it once the pointer is on it)
//   ink       the top or the bottom of a letter or of its marks cut: the ink of the letters themselves (canvas measureText
//             in the element's own font), against the box that clips it; a list's and a field's inner box too
//   hidden    lines out of a box that neither scrolls nor says that there is more
//   out       a text (or its ground) drawn outside the card, button or column it belongs to, or outside the window
//   overlap   two texts drawn one over the other
//   sideways  a box that has to be scrolled sideways
//   control   a button, a field or a link cut or out of the window
(() => {
  const TOLERANCE = 1.5;
  const pen = document.createElement("canvas").getContext("2d");
  const px = (s) => parseFloat(s) || 0;

  window.talibFits = () => {
    const faults = new Map();
    const styles = new Map();
    const css = (el) => {
      let s = styles.get(el);
      if (s === undefined) styles.set(el, (s = getComputedStyle(el)));
      return s;
    };
    const clear = (c) => c === "transparent" || /,\s*0\)$|\/\s*0\)$/.test(c);
    const grounded = (el) => !clear(css(el).backgroundColor);
    const edge = (el, s) => px(css(el)[`border${s}Width`]) > 0 && !clear(css(el)[`border${s}Color`]);
    const edged = (el) => ["Left", "Right"].some((s) => edge(el, s));
    const onTop = (el) => el.matches?.(":popover-open, dialog[open]") ?? false;

    const name = (el) => {
      const own = [];
      for (let p = el; p !== null && p !== document.body && own.length < 3; p = p.parentElement) {
        const classes = [...p.classList].filter((c) => !/^(on|opened|active)$/.test(c)).slice(0, 3);
        own.unshift(p.tagName.toLowerCase() + classes.map((c) => `.${c}`).join(""));
      }
      const id = el.closest("[data-robotframework-id]")?.getAttribute("data-robotframework-id") ?? "";
      return `${id.replace(/\d+/g, "N")} | ${own.join(" > ")}`;
    };
    const tell = (kind, el, by, text, more = "") => {
      const key = `${kind} ${more} ${name(el)}`;
      const r = el.getBoundingClientRect();
      const old = faults.get(key);
      if (old !== undefined) old.count += 1;
      if (old !== undefined && old.by >= by) return;
      faults.set(key, {
        kind, where: name(el), more, by: Math.round(by * 10) / 10, count: old?.count ?? 1,
        text: text.replace(/\s+/g, " ").trim().slice(0, 90),
        at: [r.left, r.top, r.width, r.height].map(Math.round),
      });
    };

    /** The box an element is laid in, as far as clipping goes: a positioned one is not cut by those between. */
    const holder = (el) => {
      const s = css(el);
      if (s.position === "fixed" || onTop(el)) return null;
      if (s.position !== "absolute") return el.parentElement;
      let p = el.parentElement;
      while (p !== null && css(p).position === "static" && css(p).transform === "none") p = p.parentElement;
      return p;
    };
    const inner = (el) => {
      const r = el.getBoundingClientRect();
      const left = r.left + el.clientLeft;
      const top = r.top + el.clientTop;
      return { left, top, right: left + el.clientWidth, bottom: top + el.clientHeight };
    };
    const column = (el) => {
      const r = el.getBoundingClientRect();
      const s = css(el);
      return {
        left: r.left + px(s.borderLeftWidth) + px(s.paddingLeft),
        right: r.right - px(s.borderRightWidth) - px(s.paddingRight),
        top: r.top + px(s.borderTopWidth) + px(s.paddingTop),
        bottom: r.bottom - px(s.borderBottomWidth) - px(s.paddingBottom),
      };
    };
    const blockOf = (el) => {
      let b = el;
      while (b !== null && (css(b).display === "inline" || css(b).display === "contents")) b = b.parentElement;
      return b;
    };

    const fonts = new Map();
    const fontOf = (el) => {
      const s = css(el);
      const font = `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;
      let f = fonts.get(font);
      if (f === undefined) {
        pen.font = font;
        const m = pen.measureText("ح");
        fonts.set(font, (f = { font, up: m.fontBoundingBoxAscent, down: m.fontBoundingBoxDescent, em: px(s.fontSize), words: new Map() }));
      }
      return f;
    };
    const inkOf = (f, word) => {
      let ink = f.words.get(word);
      if (ink === undefined) {
        pen.font = f.font;
        const m = pen.measureText(word);
        f.words.set(word, (ink = { up: m.actualBoundingBoxAscent, down: m.actualBoundingBoxDescent, width: m.width }));
      }
      return ink;
    };
    /** Where the letters stand in a line's box: the box is as high as the font says, the baseline at its ascent. A box
     *  drawn at another scale (the chain tree's zoom) has its letters at it too. */
    const scaleOf = (f, top, bottom) => {
      const k = (bottom - top) / (f.up + f.down);
      return Math.abs(k - 1) > 0.06 ? k : 1;
    };
    const baseOf = (f, top, bottom, k = 1) => top + (bottom - top - (f.up + f.down) * k) / 2 + f.up * k;

    /** The words of a line with their own ink, only when it matters: each is measured. */
    const wordsOf = (line) => {
      if (line.words !== undefined) return line.words;
      line.words = [];
      const range = document.createRange();
      for (const m of line.node.data.matchAll(/\S+/g)) {
        range.setStart(line.node, m.index);
        range.setEnd(line.node, m.index + m[0].length);
        for (const r of range.getClientRects()) {
          if (Math.abs(r.top - line.top) > 2 || r.right < line.left - 1 || r.left > line.right + 1) continue;
          const ink = inkOf(line.font, m[0]);
          const k = scaleOf(line.font, r.top, r.bottom);
          const base = baseOf(line.font, r.top, r.bottom, k);
          line.words.push({ text: m[0], left: r.left, right: r.right, top: base - ink.up * k, bottom: base + ink.down * k });
        }
      }
      return line.words;
    };

    const told = (text) => text.replace(/[\u200c\u200e\u200f\s]/g, "").replace(/…$/, "");
    /** Whether the whole text is told by a title once the pointer is on it. */
    const isTold = (el, whole) => {
      // a narrator's name: his card tells it (app/ui/src/narratorCard.ts)
      if (el.closest('a[href^="#/narrator/"], [data-card-of]') !== null && el.closest("[data-no-card]") === null) return true;
      el.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
      el.dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));
      for (let p = el; p !== null; p = p.parentElement) {
        const t = p.getAttribute("title");
        if (t !== null && told(t).includes(told(whole))) return true;
        if (t !== null) return false;
      }
      return false;
    };
    const clamped = (el) => !/^(none|)$/.test(css(el).webkitLineClamp ?? "");

    const lines = [];
    /** Follows a line out through the boxes that hold it. */
    const follow = (line) => {
      const { el, font } = line;
      const text = line.node.data;
      const seen = { left: line.left, right: line.right, top: line.top, bottom: line.bottom };
      const most = { top: line.top - font.em * 0.3, bottom: line.bottom + font.em * 0.3 };
      let x = true;
      let y = true;
      const inkBeyond = (top, bottom) => {
        if (most.top >= top && most.bottom <= bottom) return null;
        let worst = null;
        for (const w of wordsOf(line)) {
          if (w.right <= seen.left || w.left >= seen.right) continue;
          const by = Math.max(top - w.top, w.bottom - bottom);
          if (by > (worst?.by ?? TOLERANCE)) worst = { by, word: w.text, side: top - w.top > w.bottom - bottom ? "top" : "bottom" };
        }
        return worst;
      };
      for (let p = el; p !== null && p !== document.documentElement; p = holder(p)) {
        const s = css(p);
        const inline = s.display === "inline";
        if (!inline && s.display !== "contents") {
          const c = inner(p);
          const scrollsX = /auto|scroll/.test(s.overflowX);
          const scrollsY = /auto|scroll/.test(s.overflowY);
          // a row laid out only when it is seen (content-visibility) is painted within its own box
          const paints = s.contentVisibility === "auto" || /paint|strict|content/.test(s.contain ?? "");
          if (!scrollsX && (paints || s.overflowX !== "visible") && x) {
            const by = Math.max(c.left - seen.left, seen.right - c.right);
            if (by > TOLERANCE) {
              if ((s.textOverflow === "ellipsis" && !/flex|grid/.test(s.display)) || clamped(p)) {
                if (!isTold(el, p.textContent)) tell("ellipsis", p, by, p.textContent);
              } else tell("side", el, by, text, c.left - seen.left > seen.right - c.right ? "left" : "right");
            }
            seen.left = Math.max(seen.left, c.left);
            seen.right = Math.min(seen.right, c.right);
          }
          if (!scrollsY && (paints || s.overflowY !== "visible") && y) {
            const middle = (line.top + line.bottom) / 2;
            if (middle > c.bottom || middle < c.top) {
              if (clamped(p)) {
                if (!isTold(el, p.textContent)) tell("ellipsis", p, middle - c.bottom, p.textContent);
                if (most.top < c.bottom - TOLERANCE) {
                  const peeks = wordsOf(line).some((w) => w.top < c.bottom - TOLERANCE && w.right > seen.left && w.left < seen.right);
                  if (peeks) tell("ink", p, c.bottom - most.top, text, "of the line after the last");
                }
              } else tell("hidden", el, middle - c.bottom, text);
              return null;
            }
            const cut = inkBeyond(c.top, c.bottom);
            if (cut !== null) tell("ink", el, cut.by, `${cut.word} | ${text}`, cut.side);
            seen.top = Math.max(seen.top, c.top);
            seen.bottom = Math.min(seen.bottom, c.bottom);
          }
          if (scrollsX) {
            seen.left = Math.max(seen.left, c.left);
            seen.right = Math.min(seen.right, c.right);
          }
          if (scrollsY && y) {
            const cut = inkBeyond(c.top - p.scrollTop, c.top - p.scrollTop + p.scrollHeight);
            if (cut !== null) tell("ink", el, cut.by, `${cut.word} | ${text}`, `${cut.side}, at the end of a scroll`);
            seen.top = Math.max(seen.top, c.top);
            seen.bottom = Math.min(seen.bottom, c.bottom);
          }
          if (scrollsX) x = false;
          if (scrollsY) y = false;
          if ((x && (grounded(p) || edged(p))) || (y && (grounded(p) || edge(p, "Top") || edge(p, "Bottom")))) {
            const r = p.getBoundingClientRect();
            const by = x && (grounded(p) || edged(p)) ? Math.max(r.left - seen.left, seen.right - r.right) : 0;
            if (by > TOLERANCE) tell("out", el, by, text, `of ${name(p).split(" > ").pop()}`);
            const over = y ? inkBeyond(grounded(p) || edge(p, "Top") ? r.top : -Infinity, grounded(p) || edge(p, "Bottom") ? r.bottom : Infinity) : null;
            if (over !== null) tell("out", el, over.by, `${over.word} | ${text}`, `${over.side} of ${name(p).split(" > ").pop()}`);
            if (/absolute|fixed/.test(s.position) || onTop(p)) {
              // a card over the page: what is under it does not hold it, the window does
              if (s.position !== "absolute") break;
            }
          }
        }
      }
      if (x) {
        const by = Math.max(-seen.left, seen.right - innerWidth);
        if (by > TOLERANCE) tell("out", el, by, text, "of the window");
      }
      if (y) {
        const over = inkBeyond(0, innerHeight);
        if (over !== null) tell("out", el, over.by, `${over.word} | ${text}`, "of the window, up or down");
      }
      line.seen = seen;
      return seen.right - seen.left > 1 && seen.bottom - seen.top > 1 ? line : null;
    };

    const visible = (el) => el.checkVisibility?.({ contentVisibilityAuto: true, visibilityProperty: true, opacityProperty: true }) ?? true;
    const range = document.createRange();
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const node = walker.currentNode;
      const el = node.parentElement;
      if (node.data.trim() === "" || el.closest("option, script, style, textarea, svg, canvas") || !visible(el)) continue;
      range.selectNodeContents(node);
      const block = blockOf(el);
      const font = fontOf(el);
      const within = column(block);
      let last = null;
      for (const r of range.getClientRects()) {
        if (r.width < 1) continue;
        const { left, right, top, bottom } = r;
        // the parts of a line in two directions (a number in a sentence) are one line
        if (last !== null && Math.abs(last.top - top) < 1 && Math.abs(last.bottom - bottom) < 1) {
          last.left = Math.min(last.left, left);
          last.right = Math.max(last.right, right);
          continue;
        }
        lines.push((last = { node, el, block, font, left, right, top, bottom, within }));
      }
    }
    const drawn = [];
    for (const line of lines) {
      const { el, within } = line;
      let by = Math.max(within.left - line.left, line.right - within.right);
      // spaces kept at the end of a line hang out of it, unseen
      if (by > TOLERANCE && /^(pre-wrap|break-spaces)/.test(css(el).whiteSpace)) by = Math.max(...wordsOf(line).map((w) => Math.max(within.left - w.left, w.right - within.right)));
      if (by > TOLERANCE && css(line.block).overflowX === "visible") tell("out", el, by, line.node.data, "of its column");
      if (follow(line) !== null) drawn.push(line);
    }

    // the ground of words inside a text (a matn, a passage, a mark), as wide as its lines and no wider
    for (const el of document.body.querySelectorAll("*")) {
      if (css(el).display !== "inline" || !(grounded(el) || edged(el)) || !visible(el) || el.textContent.trim() === "") continue;
      const within = column(blockOf(el));
      for (const r of el.getClientRects()) {
        const by = Math.max(within.left - r.left, r.right - within.right);
        if (r.width > 1 && by > TOLERANCE) tell("out", el, by, el.textContent, "ground, of its column");
      }
    }

    // a card, a button or a chip wider than the column it stands in: it is drawn over what is beside it
    for (const el of document.body.querySelectorAll("*")) {
      const s = css(el);
      if (/^(inline|contents|none)$/.test(s.display) || /absolute|fixed/.test(s.position) || !(grounded(el) || edged(el))) continue;
      const p = el.parentElement;
      if (p === null || css(p).display === "inline" || !visible(el) || css(p).overflowX !== "visible") continue;
      const r = el.getBoundingClientRect();
      const c = column(p);
      const by = Math.max(c.left - r.left, r.right - c.right);
      if (r.width > 1 && by > TOLERANCE) tell("out", el, by, el.textContent || el.getAttribute("placeholder") || "", "box, of its column");
    }

    // lists and fields: the box inside clips what is written in it
    for (const el of document.body.querySelectorAll("select, input:not([type=checkbox], [type=radio], [type=range], [type=file])")) {
      if (!visible(el)) continue;
      const text = el.tagName === "SELECT" ? (el.selectedOptions[0]?.text ?? "") : el.value || el.placeholder;
      if (text.trim() === "") continue;
      const f = fontOf(el);
      const ink = inkOf(f, text);
      const c = column(el);
      const base = baseOf(f, c.top, c.bottom);
      // a list is cut at its content; a field's inner box is as high as its line, never lower than the font's
      const room = el.tagName === "SELECT" ? 0 : Math.max(0, (f.up + f.down - (c.bottom - c.top)) / 2);
      const down = base + ink.down - c.bottom - room;
      const up = c.top - room - (base - ink.up);
      if (Math.max(up, down) > TOLERANCE) tell("ink", el, Math.max(up, down), text, up > down ? "top" : "bottom");
      const by = ink.width - (c.right - c.left);
      if (by > TOLERANCE && (el.tagName === "SELECT" || el.value === "") && !isTold(el, text)) tell("side", el, by, text, "left");
    }

    // two texts one over the other
    const layer = (el, common) => {
      for (let p = el; p !== null && p !== common; p = p.parentElement) {
        if (onTop(p) || (grounded(p) && css(p).position !== "static" && css(p).position !== "relative")) return true;
      }
      return false;
    };
    drawn.sort((a, b) => a.seen.top - b.seen.top);
    for (let i = 0; i < drawn.length; i++) {
      const a = drawn[i];
      for (let j = i + 1; j < drawn.length && drawn[j].seen.top < a.seen.bottom; j++) {
        const b = drawn[j];
        if (a.block === b.block || Math.min(a.seen.right, b.seen.right) - Math.max(a.seen.left, b.seen.left) < 3) continue;
        const shown = (line) => wordsOf(line).map((w) => ({
          left: Math.max(w.left, line.seen.left), right: Math.min(w.right, line.seen.right),
          top: Math.max(w.top, line.seen.top), bottom: Math.min(w.bottom, line.seen.bottom),
        }));
        let by = 0;
        for (const v of shown(a)) {
          for (const w of shown(b)) {
            const across = Math.min(v.right, w.right) - Math.max(v.left, w.left);
            const down = Math.min(v.bottom, w.bottom) - Math.max(v.top, w.top);
            if (across > 3 && down > 3) by = Math.max(by, Math.min(across, down));
          }
        }
        if (by === 0) continue;
        let common = a.el;
        while (!common.contains(b.el)) common = common.parentElement;
        if (layer(a.el, common) || layer(b.el, common)) continue;
        tell("overlap", a.el, by, `${a.node.data.trim().slice(0, 40)} × ${b.node.data.trim().slice(0, 40)}`, `with ${name(b.el).split(" > ").pop()}`);
      }
    }

    // a card over the page, or a box that scrolls, whose own top or bottom is out of the window: its end is never seen
    for (const el of document.body.querySelectorAll("*")) {
      const s = css(el);
      if (!onTop(el) && !(/auto|scroll/.test(s.overflowY) && el.scrollHeight > el.clientHeight + 1)) continue;
      if (el.tagName === "TEXTAREA" || !visible(el)) continue;
      const r = el.getBoundingClientRect();
      let top = 0;
      let bottom = innerHeight;
      for (let p = holder(el); p !== null && p !== document.documentElement; p = holder(p)) {
        const o = css(p);
        if (o.display === "inline" || o.display === "contents" || o.overflowY === "visible") continue;
        const c = inner(p);
        if (/auto|scroll/.test(o.overflowY)) {
          top = -Infinity;
          break;
        }
        top = Math.max(top, c.top);
        bottom = Math.min(bottom, c.bottom);
      }
      if (top === -Infinity) continue;
      const by = Math.max(top - r.top, r.bottom - bottom);
      if (by > TOLERANCE && r.height > 1) tell("control", el, by, el.textContent, "a card or a list past the window");
    }

    // boxes that scroll sideways, and controls out of reach
    for (const el of [document.documentElement, ...document.body.querySelectorAll("*")]) {
      const s = css(el);
      const root = el === document.documentElement;
      if ((root || /auto|scroll/.test(s.overflowX)) && el.scrollWidth > el.clientWidth + 1 && !/^(INPUT|SELECT)$/.test(el.tagName)) {
        if (root || visible(el)) tell("sideways", el, el.scrollWidth - el.clientWidth, el.textContent);
      }
      if (root || !el.matches("button, input, select, textarea, a, [role=tab]") || s.display === "inline" || !visible(el)) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) continue;
      let by = 0;
      let x = true;
      for (let p = holder(el); p !== null && p !== document.documentElement; p = holder(p)) {
        const o = css(p);
        if (o.display === "inline" || o.display === "contents") continue;
        if (/auto|scroll/.test(o.overflowX)) {
          x = false;
          break;
        }
        if (o.overflowX === "visible") continue;
        const c = inner(p);
        by = Math.max(by, c.left - r.left, r.right - c.right);
      }
      if (x) by = Math.max(by, -r.left, r.right - innerWidth);
      if (by > TOLERANCE) tell("control", el, by, el.textContent || el.getAttribute("aria-label") || el.placeholder || "");
    }
    return [...faults.values()];
  };
})();
