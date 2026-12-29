// The addresses outside the program that it names. A click on one opens it in the system's browser or mail program, never in
// the program's own window, which goes to these and to no other address: OUTSIDE in app/src-tauri/src/lib.rs has the same.

/** Where a report of a problem is sent. */
export const ISSUES = "https://github.com/studentofknowledge1/hadeth-encyclopedia/issues";
/** The latest version published, to download. */
export const RELEASE = "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest";
/** The data's archive, which the program fetches on Android. */
export const DATA = "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/tag/data-1";
/** The developer's mail. */
export const DEVELOPER = "iresearch@tutanota.com";

/** Sends the window to one of them: the program opens it outside, and the window stays. */
export function openOutside(address: string): void {
  window.location.href = address;
}
