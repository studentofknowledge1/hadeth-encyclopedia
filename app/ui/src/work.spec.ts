import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { card, closeCard, enterName } from "./narratorCard";
import { watchPointer } from "./still";
import { foldsAtWork, watchWork, worked } from "./work";

vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  get: () => Promise.resolve({ id: 4, name: "آدم" }),
}));

const after = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

describe("work in the page", () => {
  let shown = true;
  let asked = 0;
  const panel = (): Element => document.querySelector("aside")!;
  const at = (css: string): HTMLElement => document.querySelector<HTMLElement>(css)!;
  const stops: (() => void)[] = [];

  beforeEach(() => {
    shown = true;
    asked = 0;
    document.body.innerHTML =
      '<aside><a href="#/search"><b>بحث</b></a><input></aside><main><p>نص</p><button><i></i></button><input class="q"><button aria-haspopup="listbox">١</button></main>';
    stops.push(
      foldsAtWork({ over: (on) => !panel().contains(on), open: () => shown, asked: () => asked, fold: () => (shown = false) }),
      watchWork(),
      watchPointer(),
    );
  });
  afterEach(() => {
    closeCard();
    stops.splice(0).forEach((stop) => stop());
  });
  const click = (css: string): boolean => at(css).dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 }));

  it("folds the panel by a click on a control or a word typed, never by those in the panel", async () => {
    click("aside b");
    at("aside input").dispatchEvent(new Event("input", { bubbles: true }));
    await after(0);
    expect(shown).toBe(true);
    click("main i");
    // after what the click itself does
    expect(shown).toBe(true);
    await after(0);
    expect(shown).toBe(false);
    shown = true;
    at(".q").dispatchEvent(new Event("input", { bubbles: true }));
    await after(0);
    expect(shown).toBe(false);
  });

  it("is no pointer passing, no scroll, no cursor put in a box, no list opened", async () => {
    for (const [css, type] of [["p", "mousemove"], ["p", "wheel"], ["main", "scroll"], ["p", "mouseover"], [".q", "focusin"]] as const)
      at(css).dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: 5 }));
    at(".q").focus();
    click("[aria-haspopup]");
    await after(0);
    expect(shown).toBe(true);
    click("main p");
    await after(500);
    await after(0);
    expect(shown).toBe(false);
  });

  it("waits for the second click on a word of a text, which selects it", async () => {
    click("p");
    await after(300);
    click("p");
    await after(300);
    expect(shown).toBe(true);
    await after(250);
    expect(shown).toBe(false);
  });

  it("leaves the panel the click itself asked for", async () => {
    at("button").onclick = () => void asked++;
    click("button");
    await after(0);
    expect(shown).toBe(true);
  });

  it("is no name rested on: his card opens, and the name stays under the pointer", async () => {
    enterName(4, at("p"));
    await after(450);
    expect(card.id).toBe(4);
    enterName(4, at("p"), true);
    await after(50);
    expect(shown).toBe(true);
  });

  it("folds nothing under a button held down, nor under a link the pointer went to since the click", async () => {
    at("p").dispatchEvent(new MouseEvent("mousedown", { bubbles: true, buttons: 1 }));
    worked(at("p"));
    await after(0);
    expect(shown).toBe(true);
    at("p").dispatchEvent(new MouseEvent("mouseup", { bubbles: true, buttons: 0 }));
    let there: Element = at("button");
    document.elementFromPoint = () => there;
    click("p");
    at("button").dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: 9 }));
    await after(550);
    expect(shown).toBe(true);
    there = at("p");
    click("p");
    await after(550);
    expect(shown).toBe(false);
    Reflect.deleteProperty(document, "elementFromPoint");
  });

  it("is a key the page took, not one it did not, nor a shortcut or what only closes", async () => {
    at("button").onkeydown = (e) => {
      if (e.key !== "a") e.preventDefault();
    };
    const press = async (key: string, mods: KeyboardEventInit = {}): Promise<boolean> => {
      at("button").dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...mods }));
      await after(0);
      return shown;
    };
    expect(await press("a")).toBe(true);
    expect(await press("b", { ctrlKey: true })).toBe(true);
    expect(await press("Escape")).toBe(true);
    expect(await press("ArrowLeft")).toBe(false);
  });

  it("folds no panel folded already", async () => {
    shown = false;
    const fold = vi.fn();
    stops.push(foldsAtWork({ over: () => true, open: () => false, asked: () => 0, fold }));
    worked(at("p"));
    await after(0);
    expect(fold).not.toHaveBeenCalled();
  });
});
