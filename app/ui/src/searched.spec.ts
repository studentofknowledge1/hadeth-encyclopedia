import { beforeEach, describe, expect, it } from "vitest";
import { mark, openAt, openedAt, searchedIn, toOpenAt } from "./searched";
import { activeTab, goIn, openTab, resetTabs, showTab, step } from "./tabs";

const words = (label: string) => ({ label, words: { text: label } }) as unknown as Parameters<typeof mark>[0];

describe("what a text was found by", () => {
  beforeEach(() => resetTabs("/search"));

  it("goes with its tab from text to text, and is in no other", () => {
    openTab("/node/5");
    mark(words("السلام"));
    const found = activeTab();
    goIn("/node/6");
    expect(searchedIn(found)?.label).toBe("السلام");
    openTab("/book/3");
    expect(searchedIn(activeTab())).toBeNull();
    showTab(found.id);
    mark(null);
    expect(searchedIn(found)).toBeNull();
    step(-1);
    expect(searchedIn(found)?.label).toBe("السلام");
  });

  it("ends where the tab goes to another screen, and a book opened after it starts with none", () => {
    openTab("/node/5");
    mark(words("السلام"));
    goIn("/books");
    goIn("/book/3");
    expect(searchedIn(activeTab())).toBeNull();
  });

  it("is the last search's in a tab shown again", () => {
    openTab("/node/5");
    mark(words("السلام"));
    openTab("/search/x");
    openTab("/node/5");
    mark(words("الكلام"));
    expect(searchedIn(activeTab())?.label).toBe("الكلام");
  });

  it("opens a text at its words once, and again only by other words", () => {
    const opened = (label: string): boolean => {
      openTab("/node/5");
      openAt(words(label));
      const asked = toOpenAt(activeTab());
      openedAt(activeTab());
      return asked;
    };
    expect(opened("السلام")).toBe(true);
    expect(toOpenAt(activeTab())).toBe(false);
    openTab("/search/x");
    expect(opened("السلام")).toBe(false);
    expect(opened("الكلام")).toBe(true);
    openAt(words("الكلام"), true);
    expect(toOpenAt(activeTab())).toBe(true);
    goIn("/node/6");
    expect(toOpenAt(activeTab())).toBe(false);
  });

  it("asks nothing of a text found by no words", () => {
    openTab("/node/5");
    openAt(null);
    expect(toOpenAt(activeTab())).toBe(false);
  });
});
