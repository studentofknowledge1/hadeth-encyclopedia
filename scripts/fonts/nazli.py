#!/usr/bin/env python3
"""The app's Nazli (app/ui/src/fonts/Nazli-*.ttf), built from FarsiWeb's Nazli 2.900 (GPL, Nazli-GPL.txt).

    python3 -m venv <dir> && <dir>/bin/pip install fonttools uharfbuzz
    <dir>/bin/python scripts/fonts/nazli.py <folder of nazli.ttf and nazlib.ttf>

The published files are those of Arch's ttf-arabeyes-fonts (and of Debian's fonts-farsiweb; their SHA-256 in SOURCES).

Two faults are mended, no letter is changed:
- a shadda without a haraka took the haraka of the next letter («جّ طً» was drawn «جًّ ط»): the rule that draws a shadda
  and a haraka as one looked past the letters between them;
- the font tells no place for its marks; HarfBuzz then finds one for each from the shapes, up or down as the letter asks,
  and WebKitGTK (2.54, WebKit bug 255972) draws a mark moved so in the wrong place: the fatha of «أَ» lay in its hamza.
  Here the places HarfBuzz finds are the font's own: sideways in GPOS, and each height a glyph (`afii57454.y440` is the
  fatha 440 units higher), chosen by GSUB from the letter, as in noto_naskh.py.
"""
import copy
import hashlib
import sys
from collections import defaultdict
from pathlib import Path

import uharfbuzz as hb
from fontTools.otlLib import builder
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables import otTables as ot
from fontTools.ttLib.tables._g_l_y_f import Glyph, GlyphComponent

FONTS = Path(__file__).resolve().parents[2] / "app/ui/src/fonts"
SOURCES = {
    "Regular": ("nazli.ttf", "c3babb334b0d1c4f2d342fb77db9d057e841abbfa0072ca16d2016b97c2911b0"),
    "Bold": ("nazlib.ttf", "1b058b7a2ec0760e95e9a9b603eb4bec998bfa902fa8973f885d5aaccb2fde17"),
}
STEP = 40  # of 2048: the heights are told apart to 1/50 of the size
LETTERS = [chr(c) for c in (*range(0x621, 0x63B), *range(0x641, 0x64B), 0x671)]
ALEFS = "اأإآ"
HARAKAT = [chr(c) for c in range(0x64B, 0x653)]
SHADDA = "\u0651"
MARKS = [*HARAKAT, *(SHADDA + h for h in HARAKAT if h not in "\u0651\u0652"), "\u0670", SHADDA + "\u0670"]
NOTE = "Changed for Talib al-Hadith (scripts/fonts/nazli.py): the places of the marks are the font's own."


def stepped(height: float) -> int:
    return round(height / STEP) * STEP


class Shaper:
    """A font's glyphs for a text, in the order of reading: (glyph, the character it comes from, its place)."""

    def __init__(self, font: TTFont, path: Path):
        font.save(path)
        self.font = hb.Font(hb.Face(path.read_bytes()))

    def __call__(self, text: str) -> list[tuple[str, int, int, int]]:
        buffer = hb.Buffer()
        buffer.cluster_level = hb.BufferClusterLevel.CHARACTERS
        buffer.add_str(text)
        buffer.guess_segment_properties()
        hb.shape(self.font, buffer)
        out, x = [], 0
        for info, place in zip(buffer.glyph_infos, buffer.glyph_positions):
            name = self.font.glyph_to_string(info.codepoint)
            out.append((name, info.cluster, x + place.x_offset, place.y_offset))
            x += place.x_advance
        return out[::-1]


class Places:
    """Where HarfBuzz puts every mark on every form of every letter."""

    def __init__(self, shape: Shaper, marks: set[str]):
        self.shape, self.marks = shape, marks
        self.sideways: dict[tuple[str, int, str], int] = {}  # (letter, its part, mark) -> x from the letter's own place
        # what stands before the mark, the mark, what comes after it -> its height
        self.heights: dict[tuple[tuple[str, ...], str, tuple[str, ...]], int] = {}
        for letter in LETTERS:
            for before, after in (("", ""), ("", "ب"), ("ب", ""), ("ب", "ب")):
                for one in MARKS:
                    self.letter(before, letter, one, after)
                    for two in MARKS:
                        if one != two and (one == "\u0670" or two == "\u0670"):
                            self.letter(before, letter, one + two, after)
        for before in ("", "ب"):
            for alef in ALEFS:
                for on_lam in ("", *MARKS):
                    for on_alef in ("", *MARKS):
                        self.lam_alef(before, on_lam, alef, on_alef)

    def letter(self, before: str, letter: str, marks: str, after: str) -> None:
        glyphs = self.shape(before + letter + marks + after)
        at = len(before)
        own = [g for g in glyphs if at <= g[1] <= at + len(marks)]
        base = next((g for g in own if g[0] not in self.marks), None)
        if base is None:
            return
        behind: tuple[str, ...] = (base[0],)
        for name, _, x, y in own:
            if name in self.marks:
                self.sideways.setdefault((base[0], 0, name), x - base[2])
                self.heights[behind, name, ()] = stepped(y)
                behind = (*behind, name)

    def lam_alef(self, before: str, on_lam: str, alef: str, on_alef: str) -> None:
        """The two are one glyph when they are drawn, and two when the height is chosen."""
        glyphs = self.shape(before + "ل" + on_lam + alef + on_alef)
        lam = len(before)
        own = [g for g in glyphs if g[1] >= lam]
        ligature = own[0]
        fina = self.shape("ب" + alef)[-1][0]
        lam_form = self.shape(before + "ل" + "ب")[len(before)][0]
        for name, cluster, x, y in own[1:]:
            part = int(cluster > lam + len(on_lam))
            self.sideways.setdefault((ligature[0], part, name), x - ligature[2])
            if part == 0:
                self.heights[(lam_form,), name, (fina,)] = stepped(y)
            else:
                between = tuple(g[0] for g in own[1:] if g[1] <= lam + len(on_lam))
                self.heights[(lam_form, *between, fina), name, ()] = stepped(y)


def add_heights(font: TTFont, places: Places) -> dict[tuple[str, int], str]:
    """A glyph for each height a mark takes: the mark's own, moved."""
    names = {}
    for (_, mark, _), height in places.heights.items():
        if height:
            names.setdefault((mark, height), f"{mark}.y{'m' if height < 0 else ''}{abs(height)}")
    glyf, hmtx, order = font["glyf"], font["hmtx"], font.getGlyphOrder()[:]
    classes = font["GDEF"].table.GlyphClassDef.classDefs
    for (mark, height), new in names.items():
        part = GlyphComponent()
        part.glyphName, part.x, part.y, part.flags = mark, 0, height, 0x4 | 0x2
        glyph = Glyph()
        glyph.numberOfContours, glyph.components = -1, [part]
        glyf.glyphs[new], hmtx[new], classes[new] = glyph, hmtx[mark], 3
        order.append(new)
    font.setGlyphOrder(order)
    glyf.glyphOrder = order
    font["maxp"].numGlyphs = len(order)
    for new in names.values():
        glyf[new].recalcBounds(glyf)
    return names


def choose_heights(font: TTFont, places: Places, names: dict[tuple[str, int], str]) -> None:
    """The rules, in `calt`: before lam and alef become one glyph, so each has its own marks. The longest come first."""
    gsub = font["GSUB"].table
    lookups = gsub.LookupList.Lookup

    def raised(mark: str, behind: tuple[str, ...], after: tuple[str, ...]) -> str:
        return names.get((mark, places.heights.get((behind, mark, after), 0)), mark)

    def as_drawn(behind: tuple[str, ...]) -> tuple[str, ...]:
        """The marks before this one have their own height already."""
        out: list[str] = []
        for i, name in enumerate(behind):
            if name not in places.marks:
                out.append(name)
                continue
            alef = next((n for n in behind[i:] if n not in places.marks), None)
            out.append(raised(name, behind[:i], (alef,) if alef else ()))
        return tuple(out)

    grouped = defaultdict(set)  # (all but the letter, the height or 0) -> the letters, for rules that are the same
    for (behind, mark, after), height in places.heights.items():
        drawn = as_drawn(behind)
        grouped[drawn[1:], mark, after, height].add(drawn[0])
    rules = defaultdict(set)
    for (rest, mark, after, height), letters in grouped.items():
        rules[rest, after, height, frozenset(letters)].add(mark)

    first, singles, by_height, chain = len(lookups), [], {}, []
    ordered = sorted(rules.items(), key=lambda r: (-len(r[0][0]) - len(r[0][1]), r[0][0], r[0][1], r[0][2], sorted(r[0][3])))
    glyph_id = font.getReverseGlyphMap()
    for (rest, after, height, letters), marks in ordered:
        rule = ot.ChainContextSubst()
        rule.Format = 3
        # what stands before is told from the nearest on
        rule.BacktrackCoverage = [builder.buildCoverage({g}, glyph_id) for g in reversed(rest)]
        rule.BacktrackCoverage.append(builder.buildCoverage(letters, glyph_id))
        rule.InputCoverage = [builder.buildCoverage(marks, glyph_id)]
        rule.LookAheadCoverage = [builder.buildCoverage({g}, glyph_id) for g in after]
        rule.BacktrackGlyphCount, rule.InputGlyphCount = len(rule.BacktrackCoverage), 1
        rule.LookAheadGlyphCount, rule.SubstLookupRecord = len(after), []
        if height:
            if height not in by_height:
                by_height[height] = first + 1 + len(singles)
                singles.append({mark: new for (mark, at), new in names.items() if at == height})
            record = ot.SubstLookupRecord()
            record.SequenceIndex, record.LookupListIndex = 0, by_height[height]
            rule.SubstLookupRecord = [record]
        rule.SubstCount = len(rule.SubstLookupRecord)
        chain.append(rule)

    def lookup(kind: int, tables: list) -> ot.Lookup:
        out = ot.Lookup()
        out.LookupType, out.LookupFlag, out.SubTable, out.SubTableCount = kind, 0, tables, len(tables)
        return out

    lookups.append(lookup(6, chain))
    lookups.extend(lookup(1, [builder.buildSingleSubstSubtable(m)]) for m in singles)
    gsub.LookupList.LookupCount = len(lookups)

    # the shadda and its haraka are one glyph before the heights are chosen: from `liga` to `calt`
    features = gsub.FeatureList.FeatureRecord
    liga = next(r.Feature for r in features if r.FeatureTag == "liga")
    shadda = liga.LookupListIndex[-1]
    liga.LookupListIndex.remove(shadda)
    liga.LookupCount = len(liga.LookupListIndex)
    record = ot.FeatureRecord()
    record.FeatureTag, record.Feature = "calt", ot.Feature()
    record.Feature.FeatureParams, record.Feature.LookupListIndex = None, [shadda, first]
    record.Feature.LookupCount = 2
    features.append(record)
    gsub.FeatureList.FeatureCount = len(features)
    for script in gsub.ScriptList.ScriptRecord:
        system = script.Script.DefaultLangSys
        system.FeatureIndex.append(len(features) - 1)
        system.FeatureCount = len(system.FeatureIndex)


def place_sideways(font: TTFont, places: Places, names: dict[tuple[str, int], str]) -> None:
    """GPOS: each mark a class of its own, at its place on each letter; on a lam-alef, on the part it belongs to."""
    kinds = {mark: i for i, mark in enumerate(sorted({mark for _, _, mark in places.sideways}))}
    here = builder.buildAnchor(0, 0)
    marks = {mark: (kind, here) for mark, kind in kinds.items()}
    marks |= {new: (kinds[mark], here) for (mark, _), new in names.items()}
    letters, ligatures = defaultdict(dict), defaultdict(lambda: [{}, {}])
    of_two = {letter for letter, part, _ in places.sideways if part}
    for (letter, part, mark), x in places.sideways.items():
        parts = ligatures[letter][part] if letter in of_two else letters[letter]
        parts[kinds[mark]] = builder.buildAnchor(x, 0)
    glyph_id = font.getReverseGlyphMap()
    gpos = newTable("GPOS")
    table = gpos.table = ot.GPOS()
    table.Version = 0x00010000
    table.LookupList = ot.LookupList()
    table.LookupList.Lookup = [
        builder.buildLookup([builder.buildMarkBasePosSubtable(marks, letters, glyph_id)], flags=1),
        builder.buildLookup([builder.buildMarkLigPosSubtable(marks, ligatures, glyph_id)], flags=1),
    ]
    table.LookupList.LookupCount = 2
    record = ot.FeatureRecord()
    record.FeatureTag, record.Feature = "mark", ot.Feature()
    record.Feature.FeatureParams, record.Feature.LookupListIndex, record.Feature.LookupCount = None, [0, 1], 2
    table.FeatureList = ot.FeatureList()
    table.FeatureList.FeatureRecord, table.FeatureList.FeatureCount = [record], 1
    table.ScriptList = copy.deepcopy(font["GSUB"].table.ScriptList)
    for script in table.ScriptList.ScriptRecord:
        script.Script.DefaultLangSys.FeatureIndex, script.Script.DefaultLangSys.FeatureCount = [0], 1
    font["GPOS"] = gpos


def build(source: Path, out: Path) -> None:
    font = TTFont(source, recalcTimestamp=False)
    # the hints and tables of sizes know nothing of the glyphs added, and the window draws without them
    for tag in ("VDMX", "LTSH", "hdmx"):
        if tag in font:
            del font[tag]
    # the rule of the shadda and its haraka sees the letters between them (it ignored them: flags 2 and 4)
    font["GSUB"].table.LookupList.Lookup[5].LookupFlag = 1
    marks = {g for g, c in font["GDEF"].table.GlyphClassDef.classDefs.items() if c == 3}
    places = Places(Shaper(font, out), marks)
    names = add_heights(font, places)
    choose_heights(font, places, names)
    place_sideways(font, places, names)
    font["name"].setName(f"{font['name'].getDebugName(5)}; {NOTE}", 5, 3, 1, 0x409)
    font.save(out)
    print(f"{out.name}: {len(font.getGlyphOrder())} glyphs, {out.stat().st_size} bytes")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    for weight, (name, digest) in SOURCES.items():
        source = Path(sys.argv[1]) / name
        if hashlib.sha256(source.read_bytes()).hexdigest() != digest:
            print(f"{source} is not the file this was written for (SHA-256 {digest})")
            return 1
        build(source, FONTS / f"Nazli-{weight}.ttf")
    return 0


if __name__ == "__main__":
    sys.exit(main())
