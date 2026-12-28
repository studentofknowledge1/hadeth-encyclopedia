// The bundled fonts: their files are in the build, none is fetched from a network, none left to the system (whose fonts
// differ from machine to machine). All four are naskh faces for books:
//   Noto Naskh: Noto Naskh Arabic 2.021 (OFL 1.1), the heights of its marks made glyphs of their own, because WebKitGTK
//     draws a mark that the font only moves up or down off its letter; built by scripts/fonts/noto_naskh.py, which tells
//     what was changed (the licence in src/fonts/NotoNaskh-OFL.txt). The default;
//   Amiri: the Bulaq press's letters (OFL 1.1, @fontsource/amiri, its licence in src/fonts/Amiri-OFL.txt);
//   Kitab: the Monotype naskh of the printed heritage books (OFL 1.1, github.com/nuqayah/kitab-font, commit a387b617, the
//     last before phrases of another licence were added; its files unchanged, the licence in src/fonts/Kitab-OFL.txt);
//   Nazli: FarsiWeb's newspaper naskh (GPL, src/fonts/Nazli-GPL.txt), the places of its marks made its own for the same
//     reason, by scripts/fonts/nazli.py. It says itself that the source of the Nazanin it is based on is unknown; Debian
//     looked at it and distributes it as GPL 2 or later.
// The interface uses them too (style.css's --ui-font). Left out, each after looking at it in the window:
// Parastoo, Scheherazade New, Lateef and Harmattan (not of this program's kind; لَا rode above its line in the second);
// the KACST fonts (GPL 2 only, which a GPL 3 program cannot carry, and characters of the data missing) and Droid Naskh
// (no U+200C, the joiner of src/text.ts: its words break); Markazi Text (the same); KFGQPC's (their licence forbids
// selling and changing them, and WebKitGTK draws their marks off the letters, as it does Mirza's); Sahl Naskh (its
// marks on the letters); FarsiWeb's others (Debian removed four of them as not free). Amiri's weight files declare its
// Arabic and Latin subsets by unicode range, so the punctuation and digits of the basic Latin block (. : ( ) ! 0-9)
// come from the same font as the letters around them: with the Arabic subset alone they fell back to a system font, on
// another baseline (the colon and the full stop floated).
import "@fontsource/amiri/400.css";
import "@fontsource/amiri/700.css";
import "./fonts/bundled.css";

/** The fonts of the text, the reader's choice; the first is the default, and what a font no longer offered becomes. */
export const FONTS = ["Noto Naskh", "Amiri", "Kitab", "Nazli"] as const;
export type TextFont = (typeof FONTS)[number];

/** How each is named in the settings. */
export const FONT_LABEL: Record<TextFont, string> = {
  "Noto Naskh": "نسخ نوتو",
  Amiri: "الأميري",
  Kitab: "كتاب",
  Nazli: "نازلي",
};
