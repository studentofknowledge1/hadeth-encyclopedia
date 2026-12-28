#!/usr/bin/env python3
"""The app's Noto Naskh (app/ui/src/fonts/NotoNaskh-*.ttf), built from Noto Naskh Arabic 2.021 (OFL 1.1).

    python3 -m venv <dir> && <dir>/bin/pip install fonttools
    <dir>/bin/python scripts/fonts/noto_naskh.py <folder of the published files>

The published files: NotoNaskhArabic-Regular.ttf and -Bold.ttf, unhinted, of
https://github.com/notofonts/notofonts.github.io/tree/main/fonts/NotoNaskhArabic/unhinted/ttf (their SHA-256 in SOURCES).

Why: the font puts its dots and harakat at their height by GPOS, and WebKitGTK (2.54, WebKit bug 255972) draws a glyph
that GPOS moves up or down in the wrong place: the dots stood off their letters. Here every height a mark takes is a glyph
of its own (`uni064E.y120` is the fatha 120 units higher), chosen by GSUB from what the mark stands on; GPOS is left with
the sideways places, which WebKit draws well. The letters, their shapes and the places of the marks are the font's own, to
within half a STEP; only the characters of the books and of the app are kept, and the height of the small
letters is told (SMALL_LETTERS).

One place is corrected: the font tells no place for the hamza under the alef of «لإ», which fell between the letters
(«الْإِمَامُ»); it stands under the foot of that alef, where its kasra does.
"""
import copy
import hashlib
import sys
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables as ot
from fontTools.ttLib.tables._g_l_y_f import Glyph, GlyphComponent

FONTS = Path(__file__).resolve().parents[2] / "app/ui/src/fonts"
SOURCES = {
    "Regular": "c34fdbd98af4dbc45ca192a23d2eeb77032add83086f5fe32957d23b3f36b221",
    "Bold": "380ac34b249d336e1a43c21053df440594e1e3db8f75fabd4d85b649ca1ea4c6",
}
# The heights are told apart to this many units of 1000: finer, and the rules outgrow the 64 KB offsets of GSUB.
STEP = 20
# The alef after a lam, in its two shapes, and where its foot is.
ALEF_AFTER_LAM = {"uni0627.fina.rlig": 152, "uni0627.fina.rlig.2": 166}
JOINED_ALEF, HAMZA_BELOW = "uni0627.fina", "uni0655"
# The height of the small letters, which the font leaves at 0: the window then guessed more, and what it sets in the middle
# of a line (the dot of a narrator's grade) stood above his name. As high as Amiri's at the size the app draws it (92%).
SMALL_LETTERS = 470
FEATURES = ["ccmp", "locl", "isol", "init", "medi", "fina", "rlig", "liga", "calt", "mark", "mkmk", "kern", "rtlm"]
NOTE = "Changed for Talib al-Hadith (scripts/fonts/noto_naskh.py): the heights of the marks are glyphs."


def characters() -> set[int]:
    """The characters of the data (characters.txt), and those the app writes itself."""
    lines = (FONTS / "characters.txt").read_text(encoding="utf-8").splitlines()
    data = {int(line.split()[0][2:], 16) for line in lines if line.startswith("U+")}
    basic, letters, harakat, digits = range(0x20, 0x7F), range(0x621, 0x64B), range(0x64B, 0x653), range(0x660, 0x66E)
    others = {0x670, 0x671, 0x25CC, 0xA0, 0x200C, 0x200D, 0x200E, 0x200F, 0xFDFA}
    return data | others | set(basic) | set(letters) | set(harakat) | set(digits)


def cut(font: TTFont) -> None:
    """Leaves the characters and the features the app draws."""
    options = subset.Options()
    options.layout_features = FEATURES
    options.hinting = False
    options.name_IDs = ["*"]
    options.glyph_names = True
    options.notdef_outline = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=characters())
    subsetter.subset(font)


def subtables(lookup) -> list:
    return [getattr(s, "ExtSubTable", s) for s in lookup.SubTable]


def stepped(height: int) -> int:
    return round(height / STEP) * STEP


def place_the_hamza(font: TTFont) -> None:
    """The hamza below, under the alef after a lam: as high as under the other joined alef."""
    for lookup in font["GPOS"].table.LookupList.Lookup:
        for st in subtables(lookup):
            if type(st).__name__ != "MarkBasePos":
                continue
            if HAMZA_BELOW not in st.MarkCoverage.glyphs or JOINED_ALEF not in st.BaseCoverage.glyphs:
                continue
            bases = dict(zip(st.BaseCoverage.glyphs, st.BaseArray.BaseRecord))
            kind = st.MarkArray.MarkRecord[st.MarkCoverage.glyphs.index(HAMZA_BELOW)].Class
            height = bases[JOINED_ALEF].BaseAnchor[kind].YCoordinate
            for alef, foot in ALEF_AFTER_LAM.items():
                if alef not in bases:
                    bases[alef] = ot.BaseRecord()
                    bases[alef].BaseAnchor = [None] * st.ClassCount
                if bases[alef].BaseAnchor[kind] is None:
                    anchor = ot.Anchor()
                    anchor.Format, anchor.XCoordinate, anchor.YCoordinate = 1, foot, height
                    bases[alef].BaseAnchor[kind] = anchor
            st.BaseCoverage.glyphs = sorted(bases, key=font.getGlyphID)
            st.BaseArray.BaseRecord = [bases[g] for g in st.BaseCoverage.glyphs]
            st.BaseArray.BaseCount = len(bases)


class Attachment:
    """A subtable that puts marks on letters or on other marks: the marks' anchors, those of what they stand on."""

    def __init__(self, st, marks: set[str]):
        kind = type(st).__name__
        self.on_marks = kind == "MarkMarkPos"
        self.sees = marks
        if self.on_marks:
            cover, array = st.Mark1Coverage, st.Mark1Array
            under = [(g, r.Mark2Anchor) for g, r in zip(st.Mark2Coverage.glyphs, st.Mark2Array.Mark2Record)]
        elif kind == "MarkLigPos":
            cover, array = st.MarkCoverage, st.MarkArray
            attach = zip(st.LigatureCoverage.glyphs, st.LigatureArray.LigatureAttach)
            under = [(g, r.ComponentRecord[-1].LigatureAnchor) for g, r in attach]
        else:
            cover, array = st.MarkCoverage, st.MarkArray
            under = [(g, r.BaseAnchor) for g, r in zip(st.BaseCoverage.glyphs, st.BaseArray.BaseRecord)]
        self.marks = {g: (r.Class, r.MarkAnchor.YCoordinate) for g, r in zip(cover.glyphs, array.MarkRecord)}
        self.under = {g: {c: a.YCoordinate for c, a in enumerate(anchors) if a} for g, anchors in under}
        # the heights each mark takes here: {mark: {height: the glyphs it stands on}}
        self.heights = defaultdict(lambda: defaultdict(set))


def attachments(font: TTFont) -> list[Attachment]:
    gdef = font["GDEF"].table
    marks = {g for g, c in gdef.GlyphClassDef.classDefs.items() if c == 3}
    out = []
    for lookup in font["GPOS"].table.LookupList.Lookup:
        filtered = lookup.LookupFlag & 16
        sees = set(gdef.MarkGlyphSetsDef.Coverage[lookup.MarkFilteringSet].glyphs) if filtered else marks
        for st in subtables(lookup):
            if type(st).__name__ in ("MarkBasePos", "MarkLigPos", "MarkMarkPos"):
                out.append(Attachment(st, sees))
    return out


def heights(attached: list[Attachment], marks: set[str]) -> dict[tuple[str, int], str]:
    """Every height a mark can take and the name of its glyph: on the letters, then on the marks that stand on them."""
    names: dict[tuple[str, int], str] = {}

    def name(mark: str, height: int) -> str:
        at = stepped(height)
        return names.setdefault((mark, at), f"{mark}.y{'m' if at < 0 else ''}{abs(at)}")

    for a in attached:
        if a.on_marks:
            continue
        for mark, (kind, y) in a.marks.items():
            for letter, anchors in a.under.items():
                if kind in anchors:
                    a.heights[mark][stepped(anchors[kind] - y)].add(letter)
                    name(mark, anchors[kind] - y)
    for mark in sorted(marks):
        name(mark, 0)
    # three marks at most stand one on the other
    for _ in range(3):
        known = list(names)
        for a in attached:
            if not a.on_marks:
                continue
            for mark, (kind, y) in a.marks.items():
                for below, raised in known:
                    if kind not in a.under.get(below, {}):
                        continue
                    height = a.under[below][kind] + raised - y
                    a.heights[mark][stepped(height)].update({name(below, raised)} | ({below} if raised == 0 else set()))
                    name(mark, height)
    return names


def add_glyphs(font: TTFont, names: dict[tuple[str, int], str]) -> None:
    """A glyph for each height: the mark's own, moved."""
    glyf, hmtx, gdef = font["glyf"], font["hmtx"], font["GDEF"].table
    order = font.getGlyphOrder()[:]
    for (mark, height), new in names.items():
        if glyf[mark].numberOfContours == 0:
            glyph = copy.deepcopy(glyf[mark])
        else:
            part = GlyphComponent()
            part.glyphName, part.x, part.y, part.flags = mark, 0, height, 0x4 | 0x2
            glyph = Glyph()
            glyph.numberOfContours, glyph.components = -1, [part]
        glyf.glyphs[new] = glyph
        hmtx[new] = hmtx[mark]
        order.append(new)
        gdef.GlyphClassDef.classDefs[new] = 3
        if gdef.MarkAttachClassDef and mark in gdef.MarkAttachClassDef.classDefs:
            gdef.MarkAttachClassDef.classDefs[new] = gdef.MarkAttachClassDef.classDefs[mark]
    font.setGlyphOrder(order)
    glyf.glyphOrder = order
    font["maxp"].numGlyphs = len(order)
    for new in names.values():
        glyf[new].recalcBounds(glyf)
    for cover in gdef.MarkGlyphSetsDef.Coverage if gdef.MarkGlyphSetsDef else []:
        raised = {new for (mark, _), new in names.items() if mark in cover.glyphs}
        cover.glyphs = sorted(set(cover.glyphs) | raised, key=font.getGlyphID)


def anchor_glyphs(font: TTFont, names: dict[tuple[str, int], str]) -> None:
    """The new glyphs in GPOS: their anchors moved with them, so GPOS has no height left to give."""
    of = defaultdict(list)
    for (mark, height), new in names.items():
        of[mark].append((height, new))

    def moved(anchor, height: int):
        out = ot.Anchor()
        out.Format, out.XCoordinate, out.YCoordinate = 1, anchor.XCoordinate, anchor.YCoordinate + height
        return out

    def mark_record(record, height: int):
        out = ot.MarkRecord()
        out.Class, out.MarkAnchor = record.Class, moved(record.MarkAnchor, height)
        return out

    def under_record(record, height: int):
        out = ot.Mark2Record()
        out.Mark2Anchor = [a and moved(a, height) for a in record.Mark2Anchor]
        return out

    def widened(cover, records: list, raised) -> list:
        all_of = dict(zip(cover.glyphs, records))
        for glyph in list(all_of):
            for height, new in of.get(glyph, ()):
                all_of[new] = raised(all_of[glyph], height)
        cover.glyphs = sorted(all_of, key=font.getGlyphID)
        return [all_of[g] for g in cover.glyphs]

    for lookup in font["GPOS"].table.LookupList.Lookup:
        for st in subtables(lookup):
            kind = type(st).__name__
            if kind in ("MarkBasePos", "MarkLigPos"):
                st.MarkArray.MarkRecord = widened(st.MarkCoverage, st.MarkArray.MarkRecord, mark_record)
            elif kind == "MarkMarkPos":
                st.Mark1Array.MarkRecord = widened(st.Mark1Coverage, st.Mark1Array.MarkRecord, mark_record)
                st.Mark2Array.Mark2Record = widened(st.Mark2Coverage, st.Mark2Array.Mark2Record, under_record)


def rules(attached: list[Attachment], names: dict[tuple[str, int], str]) -> list[tuple[range, set, dict, set]]:
    """How many glyphs may stand between a mark and what it stands on, which they are, the height on each, the marks this
    is the same for: the last attachment first, as GPOS lets the last one win. But a mark right after its letter before
    all, most are, and nothing else can be true of it then: the rules are tried one by one."""
    every = set(names.values()) | {mark for mark, _ in names}
    on_letters, others = [], []
    for a in reversed(attached):
        # between a mark and what it stands on: any mark for a letter, for a mark those its lookup does not see
        between = {g for (mark, height), new in names.items() if mark not in a.sees for g in (mark, new)}
        between = between if a.on_marks else every
        same = defaultdict(set)
        for mark in a.marks:
            on = {glyph: height for height, glyphs in a.heights.get(mark, {}).items() for glyph in glyphs}
            if on:
                same[frozenset(on.items())].add(mark)
        for on, marks in same.items():
            if not a.on_marks:
                on_letters.append((range(1), between, dict(on), marks))
            if between:
                others.append((range(0 if a.on_marks else 1, 3), between, dict(on), marks))
            elif a.on_marks:
                others.append((range(1), between, dict(on), marks))
    return on_letters + others


def choose_glyphs(font: TTFont, attached: list[Attachment], names: dict[tuple[str, int], str]) -> None:
    """The rules in GSUB, as the feature `dist`, which every engine applies to Arabic and after its letters are joined."""
    gsub = font["GSUB"].table
    lookups = gsub.LookupList.Lookup

    def cover(glyphs):
        out = ot.Coverage()
        out.glyphs = sorted(glyphs, key=font.getGlyphID)
        return out

    def lookup(kind: int, tables: list):
        out = ot.Lookup()
        out.LookupType, out.LookupFlag, out.SubTable, out.SubTableCount = kind, 0, tables, len(tables)
        return out

    first = len(lookups)
    raising: dict[int, int] = {}  # height -> its lookup
    singles, chain = [], []
    for passes, between, on, marks in rules(attached, names):
        # one table for the marks, what stands before them told by its class: a class for each height, so the window
        # looks a mark up once and not through a table for each height (a long page took four times Amiri's time)
        shared = Counter(on.values())
        heights_here = sorted(shared, key=lambda height: (-shared[height], height))
        kinds = {glyph: heights_here.index(height) + 2 for glyph, height in on.items()}
        if between & set(on):
            raise ValueError("a glyph is both passed over and stood on")
        kinds |= dict.fromkeys(between, 1)
        table = ot.ChainContextSubst()
        table.Format, table.Coverage = 2, cover(marks)
        table.BacktrackClassDef, table.InputClassDef, table.LookAheadClassDef = (ot.ClassDef() for _ in range(3))
        table.BacktrackClassDef.classDefs = kinds
        table.InputClassDef.classDefs = dict.fromkeys(marks, 1)
        table.LookAheadClassDef.classDefs = {}
        of_marks = ot.ChainSubClassSet()
        of_marks.ChainSubClassRule = []
        for height in heights_here:
            if height not in raising:
                single = ot.SingleSubst()
                single.mapping = {mark: new for (mark, at), new in names.items() if at == height}
                raising[height] = first + 1 + len(singles)
                singles.append(lookup(1, [single]))
        # the nearest first: right before the mark, then past one other mark, then past two
        for passed, (i, height) in product(passes, enumerate(heights_here)):
            rule = ot.ChainSubClassRule()
            rule.Backtrack, rule.BacktrackGlyphCount = [1] * passed + [i + 2], passed + 1
            rule.Input, rule.GlyphCount = [], 1
            rule.LookAhead, rule.LookAheadGlyphCount = [], 0
            record = ot.SubstLookupRecord()
            record.SequenceIndex, record.LookupListIndex = 0, raising[height]
            rule.SubstLookupRecord, rule.SubstCount = [record], 1
            of_marks.ChainSubClassRule.append(rule)
        of_marks.ChainSubClassRuleCount = len(of_marks.ChainSubClassRule)
        table.ChainSubClassSet, table.ChainSubClassSetCount = [None, of_marks], 2
        chain.append(table)
    lookups.append(lookup(6, chain))
    lookups.extend(singles)
    gsub.LookupList.LookupCount = len(lookups)

    feature = ot.FeatureRecord()
    feature.FeatureTag, feature.Feature = "dist", ot.Feature()
    feature.Feature.FeatureParams, feature.Feature.LookupListIndex, feature.Feature.LookupCount = None, [first], 1
    features = gsub.FeatureList.FeatureRecord
    features.append(feature)
    gsub.FeatureList.FeatureCount = len(features)
    for script in gsub.ScriptList.ScriptRecord:
        for system in [script.Script.DefaultLangSys, *(r.LangSys for r in script.Script.LangSysRecord)]:
            if system:
                system.FeatureIndex.append(len(features) - 1)
                system.FeatureCount = len(system.FeatureIndex)


def build(source: Path, out: Path) -> None:
    font = TTFont(source, recalcTimestamp=False)
    cut(font)
    place_the_hamza(font)
    attached = attachments(font)
    marks = {g for g, c in font["GDEF"].table.GlyphClassDef.classDefs.items() if c == 3}
    names = heights(attached, marks)
    add_glyphs(font, names)
    anchor_glyphs(font, names)
    choose_glyphs(font, attached, names)
    font["OS/2"].sxHeight = SMALL_LETTERS
    version = font["name"].getDebugName(5)
    font["name"].setName(f"{version}; {NOTE}", 5, 3, 1, 0x409)
    font.save(out)
    print(f"{out.name}: {len(font.getGlyphOrder())} glyphs, {out.stat().st_size} bytes")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    for weight, digest in SOURCES.items():
        source = Path(sys.argv[1]) / f"NotoNaskhArabic-{weight}.ttf"
        if hashlib.sha256(source.read_bytes()).hexdigest() != digest:
            print(f"{source} is not the file this was written for (SHA-256 {digest})")
            return 1
        build(source, FONTS / f"NotoNaskh-{weight}.ttf")
    return 0


if __name__ == "__main__":
    sys.exit(main())
