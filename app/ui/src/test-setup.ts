import { enableAutoUnmount } from "@vue/test-utils";
import { afterEach } from "vitest";
import { tabs } from "./tabs";
localStorage.setItem('talib.test.digits', 'latin');

// jsdom has no showModal and close on <dialog> (ModalDialog.vue): opening sets `open`, closing clears it and says so
HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement): void {
  this.open = true;
};
HTMLDialogElement.prototype.close = function (this: HTMLDialogElement): void {
  if (!this.open) return;
  this.open = false;
  this.dispatchEvent(new Event("close"));
};

// nor scrollIntoView (the tab bar brings the tab shown into view, the narrators' list the narrator chosen): a no-op a
// test can spy on
Element.prototype.scrollIntoView = function (): void {};

// nor popovers (a list closes itself as an option is picked: OptionPicker.vue)
HTMLElement.prototype.hidePopover = function (): void {};

// nor matchMedia (prefs.ts follows the system's dark theme)
globalThis.matchMedia = ((query: string) => ({
  matches: false,
  media: query,
  addEventListener: () => undefined,
  removeEventListener: () => undefined,
  addListener: () => undefined,
  removeListener: () => undefined,
  dispatchEvent: () => false,
  onchange: null,
})) as unknown as typeof matchMedia;

// a screen of an earlier test would go on answering route changes and calls of the next one
enableAutoUnmount(afterEach);

// what a screen chose is kept in its tab (tabs.ts's tabState): each test starts with nothing chosen
afterEach(() => {
  for (const t of tabs.list) t.view = t.stack.map(() => ({}));
});
// nor is GitHub asked for a newer version, as a first start does (update.ts)
localStorage.setItem('talib.updateAsked', '1');
