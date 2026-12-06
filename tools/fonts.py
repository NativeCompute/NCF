#!/usr/bin/env python3
import hashlib
import shutil
import sys
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib import instancer

ROOT = Path(__file__).resolve().parent.parent
SOURCE = "googlefonts/variable/MonaSans[wdth,wght].ttf"
WEB = "fonts/webfonts/variable/MonaSansVF[wdth,opsz,wght].woff2"
FAMILY = "NCF Sans"

CUTS = [
    ("Regular", 100, 400),
    ("Medium", 100, 500),
    ("SemiBold", 100, 600),
    ("Bold", 100, 700),
    ("Display", 112, 700),
    ("Heading", 108, 700),
]

TEXT = (
    list(range(0x20, 0x7F))
    + list(range(0xA0, 0x180))
    + list(range(0x2010, 0x2028))
    + list(range(0x2030, 0x203B))
    + [0x0131, 0x0152, 0x0153, 0x02C6, 0x02DA, 0x02DC, 0x20AC, 0x2122, 0x2212, 0x2215]
    + [0x2190, 0x2191, 0x2192, 0x2193, 0x2713, 0x2318, 0x2325, 0x21E7, 0x23CE, 0x232B]
)

KERN = [*range(0x20, 0x7F), *range(0xA0, 0x180), *range(0x2010, 0x2028), 0x2039, 0x203A]
KERN_MIN = 10
KERN_CHUNK = 10000


def subset(font, unicodes, keep_layout):
    o = Options()
    o.layout_features = ["*"] if keep_layout else []
    o.name_IDs = ["*"]
    o.name_languages = ["*"]
    o.notdef_outline = True
    o.glyph_names = True
    o.hinting = False
    o.legacy_kern = True
    o.drop_tables = ["DSIG", "STAT", "MVAR", "HVAR", "gasp", "prep"]
    s = Subsetter(o)
    s.populate(unicodes=unicodes)
    s.subset(font)


def tabular(font):
    gsub = font["GSUB"].table
    swap = {}
    for fr in gsub.FeatureList.FeatureRecord:
        if fr.FeatureTag == "tnum":
            for i in fr.Feature.LookupListIndex:
                for st in gsub.LookupList.Lookup[i].SubTable:
                    swap.update(st.mapping)
    for t in font["cmap"].tables:
        for u, g in list(t.cmap.items()):
            if g in swap:
                t.cmap[u] = swap[g]


def pair_value(v):
    if v is None:
        return 0
    return getattr(v, "XAdvance", 0) or 0


def kerning(font):
    gpos = font["GPOS"].table
    cmap = font.getBestCmap()
    want = {cmap[u] for u in KERN if u in cmap}
    pairs = {}
    lookups = set()
    for fr in gpos.FeatureList.FeatureRecord:
        if fr.FeatureTag == "kern":
            lookups.update(fr.Feature.LookupListIndex)
    for i in sorted(lookups):
        lk = gpos.LookupList.Lookup[i]
        for st in lk.SubTable:
            if lk.LookupType == 9:
                st = st.ExtSubTable
            if getattr(st, "LookupType", 2) != 2:
                continue
            firsts = [g for g in st.Coverage.glyphs if g in want]
            if st.Format == 1:
                for g in firsts:
                    ps = st.PairSet[st.Coverage.glyphs.index(g)]
                    for r in ps.PairValueRecord:
                        if r.SecondGlyph in want:
                            pairs.setdefault((g, r.SecondGlyph), pair_value(r.Value1))
            elif st.Format == 2:
                c1 = st.ClassDef1.classDefs
                c2 = st.ClassDef2.classDefs
                for g in firsts:
                    row = st.Class1Record[c1.get(g, 0)]
                    for h in sorted(want):
                        v = pair_value(row.Class2Record[c2.get(h, 0)].Value1)
                        pairs.setdefault((g, h), v)
    order = font.getReverseGlyphMap()
    kept = sorted(((a, b), v) for (a, b), v in pairs.items() if abs(v) >= KERN_MIN)
    kept.sort(key=lambda p: (order[p[0][0]], order[p[0][1]]))
    kern = newTable("kern")
    kern.version = 0
    kern.kernTables = []
    for n in range(0, len(kept), KERN_CHUNK):
        t = KernTable_format_0()
        t.version = 0
        t.coverage = 1
        t.format = 0
        t.kernTable = dict(kept[n : n + KERN_CHUNK])
        kern.kernTables.append(t)
    font["kern"] = kern
    return len(kept)


def rename(font, style):
    name = font["name"]
    full = f"{FAMILY} {style}"
    post = f"{FAMILY.replace(' ', '')}-{style}"
    for nid in (1, 2, 3, 4, 6, 16, 17, 21, 22, 25):
        name.removeNames(nameID=nid)
    for nid, value in ((1, full), (2, "Regular"), (3, f"{post};ncf"), (4, full), (6, post), (16, FAMILY), (17, style)):
        name.setName(value, nid, 3, 1, 0x409)
    font["head"].modified = font["head"].created
    font["OS/2"].fsSelection = (font["OS/2"].fsSelection & ~0b1100001) | 0b1000000
    font["head"].macStyle = 0


def cut(src, style, wdth, wght, out):
    font = TTFont(src, recalcTimestamp=False)
    font = instancer.instantiateVariableFont(font, {"wdth": wdth, "wght": wght}, updateFontNames=False)
    tabular(font)
    subset(font, TEXT, True)
    pairs = kerning(font)
    for tag in ("GPOS", "GSUB", "GDEF"):
        if tag in font:
            del font[tag]
    subset(font, TEXT, False)
    rename(font, style)
    font["OS/2"].usWeightClass = wght
    font["OS/2"].usWidthClass = 5 if wdth == 100 else 6
    font.recalcTimestamp = False
    font.save(out)
    return pairs


def main():
    if len(sys.argv) != 2:
        print("usage: python3 tools/fonts.py <mona-sans-checkout>")
        return 2
    src = Path(sys.argv[1]) / SOURCE
    out = ROOT / "crates/ncf/fonts"
    for style, wdth, wght in CUTS:
        path = out / f"{FAMILY.replace(' ', '')}-{style}.ttf"
        pairs = cut(src, style, wdth, wght, path)
        digest = hashlib.sha256(path.read_bytes()).hexdigest()[:16]
        print(f"{path.relative_to(ROOT)}  wdth={wdth} wght={wght}  {pairs} kern pairs  {path.stat().st_size} bytes  {digest}")
    web = ROOT / "web/fonts/mona-sans-vf.woff2"
    web.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(Path(sys.argv[1]) / WEB, web)
    shutil.copyfile(Path(sys.argv[1]) / "OFL.txt", out / "OFL-MonaSans.txt")
    shutil.copyfile(Path(sys.argv[1]) / "OFL.txt", ROOT / "web/fonts/LICENSE-MonaSans-OFL.txt")
    print(f"{web.relative_to(ROOT)}  unchanged from the release  {web.stat().st_size} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
