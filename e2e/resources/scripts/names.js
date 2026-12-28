// The names of narrators and scholars on the screen shown, and the links to a text, for resources/libraries/Names.py:
// what has a hover card (one of each kind of place, to rest the pointer on), and the names in the open that have none.
// A name is known by what the app itself knows: the narrators' names, the scholars who judged hadiths and narrators.
(() => {
  const api = window.__TAURI_INTERNALS__.convertFileSrc("", "talib");
  const read = (path) => fetch(api + path).then((r) => (r.ok ? r.json() : Promise.reject(new Error(`${path}: ${r.status}`))));
  const plain = (s) => (s ?? "").replace(/[\u200c\u200e\u200f]/g, "").replace(/\s+/g, " ").trim();

  /** Some records are called by a word of the language («راو», «عن»): a name of two letters is none, and one of a single
   *  word is looked for only where the app itself says there are names. */
  const names = new Set();
  window.talibNamesRead = async () => {
    const [narrators, judges, critics] = await Promise.all(["v1/narrators", "v1/judgments/scholars", "v1/critics/scholars"].map(read));
    for (const n of narrators) for (const name of [n.short_name, n.name]) names.add(plain(name));
    for (const s of [...judges, ...critics]) names.add(plain(s.name));
    for (const name of names) if (name.length < 3) names.delete(name);
    return names.size;
  };

  const NAME = 'a[href^="#/narrator/"], [data-card-of]';
  const TEXT = 'a[href^="#/node/"]';
  const seen = (el) => {
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && (el.checkVisibility?.({ checkOpacity: true, checkVisibilityCSS: true }) ?? true);
  };
  /** The kind of place an element is in: its nearest test id, and its own tags and classes from there. */
  const place = (el) => {
    const own = [];
    let p = el;
    for (; p !== null && p !== document.body && !p.hasAttribute("data-robotframework-id"); p = p.parentElement) {
      const classes = [...p.classList].filter((c) => !/^(on|opened|active|cut-end|cut-two)$/.test(c)).slice(0, 2);
      own.unshift(p.tagName.toLowerCase() + classes.map((c) => `.${c}`).join(""));
    }
    const id = p?.getAttribute?.("data-robotframework-id") ?? "";
    return `${id.replace(/\d+/g, "N")} | ${own.join(" > ")}`;
  };

  window.talibNames = () => {
    document.querySelectorAll("[data-probe]").forEach((e) => e.removeAttribute("data-probe"));
    const kinds = new Map();
    const mark = (el, what, id) => {
      const key = `${what} ${place(el)}`;
      if (kinds.has(key)) return;
      const probe = String(kinds.size);
      el.setAttribute("data-probe", probe);
      kinds.set(key, { what, place: place(el), id, probe, link: el.matches("a[href], button"), text: plain(el.textContent).slice(0, 60) });
    };
    for (const el of document.querySelectorAll(NAME)) {
      if (!seen(el)) continue;
      const id = el.getAttribute("data-card-of") ?? el.getAttribute("href").split("/")[2];
      if (id !== "") mark(el, "name", Number(id));
    }
    for (const el of document.querySelectorAll(TEXT)) if (seen(el)) mark(el, "text", Number(el.getAttribute("href").split("/")[2]));

    const bare = new Map();
    const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (texts.nextNode()) {
      const el = texts.currentNode.parentElement;
      // the words of a list's option are no element of the page
      if (el === null || el.closest(NAME) !== null || el.closest("option, script, style") !== null) continue;
      const text = plain(texts.currentNode.data).replace(/[:،]$/, "").trim();
      if (!text.includes(" ") && el.closest('[data-robotframework-id*="narrator"], [data-robotframework-id*="scholar"], [data-robotframework-id*="critic"]') === null) continue;
      if (!names.has(text) || !seen(el)) continue;
      const key = place(el);
      if (!bare.has(key)) bare.set(key, { place: key, text });
    }
    return { kinds: [...kinds.values()], bare: [...bare.values()] };
  };
})();
