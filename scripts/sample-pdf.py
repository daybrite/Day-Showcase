#!/usr/bin/env python3
# Copyright © The Daybrite Project
# SPDX-License-Identifier: MPL-2.0
"""Write the document the PDF page opens.

    python3 scripts/sample-pdf.py

writes resource/assets/pdf/tour.pdf from the repository root: five pages, each about one kind
of thing a PDF holds. It is built with the Python standard library from files this repository
already carries, so it adds no third-party content of its own:

    resource/fonts/*.ttf                    three fonts, embedded as subsets
    resource/assets/nasa/pictures/*.jpg     two photographs, embedded as the JPEG data they are
    resource/images/day_logo.png            the logo, embedded with its transparency

resource/assets/pdf/README.md records what the file contains and whose work it shows.

The content is the same on every run. Streams are compressed with zlib, so a run with another
zlib version can write different bytes for the same pages.
"""

import hashlib
import math
import pathlib
import struct
import sys
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "resource" / "assets" / "pdf" / "tour.pdf"

# ---------------------------------------------------------------------------------------------
# PDF objects
# ---------------------------------------------------------------------------------------------


class Name(str):
    """A PDF name object."""


class Ref(int):
    """A reference to the object with this number."""


class Stream:
    """A stream object. Its data is compressed unless `extra` already names a filter."""

    def __init__(self, data, extra=None):
        self.data = data
        self.extra = dict(extra or {})


def number(value):
    """A number as PDF syntax, with at most three decimals."""
    return ("%.3f" % value).rstrip("0").rstrip(".") or "0"


def serialize(value):
    """One object's value as PDF syntax."""
    if isinstance(value, Stream):
        head = dict(value.extra)
        data = value.data
        if "Filter" not in head:
            data = zlib.compress(data, 9)
            head["Filter"] = Name("FlateDecode")
        head["Length"] = len(data)
        return serialize(head) + b"\nstream\n" + data + b"\nendstream"
    if value is None:
        return b"null"
    if isinstance(value, Name):
        return b"/" + value.encode("ascii")
    if isinstance(value, Ref):
        return b"%d 0 R" % int(value)
    if isinstance(value, bool):
        return b"true" if value else b"false"
    if isinstance(value, int):
        return b"%d" % value
    if isinstance(value, float):
        return number(value).encode("ascii")
    if isinstance(value, str):
        raw = value.encode("latin-1")
        raw = raw.replace(b"\\", b"\\\\").replace(b"(", b"\\(").replace(b")", b"\\)")
        return b"(" + raw + b")"
    if isinstance(value, bytes):
        return b"<" + value.hex().encode("ascii") + b">"
    if isinstance(value, (list, tuple)):
        return b"[" + b" ".join(serialize(v) for v in value) + b"]"
    if isinstance(value, dict):
        parts = [b"/" + k.encode("ascii") + b" " + serialize(v) for k, v in value.items()]
        return b"<< " + b" ".join(parts) + b" >>"
    raise TypeError(type(value))


class Document:
    def __init__(self):
        self.objects = [None]  # object 0 is the head of the free list

    def reserve(self):
        self.objects.append(None)
        return Ref(len(self.objects) - 1)

    def add(self, value):
        ref = self.reserve()
        self.objects[ref] = value
        return ref

    def write(self, root, info):
        bodies = [serialize(o) for o in self.objects[1:]]
        # The file identifier is a digest of the objects, so it never varies between runs.
        ident = hashlib.md5(b"".join(bodies)).digest()
        trailer = {"Size": len(self.objects), "Root": root, "Info": info, "ID": [ident, ident]}
        out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
        offsets = []
        for index, body in enumerate(bodies, start=1):
            offsets.append(len(out))
            out += b"%d 0 obj\n" % index + body + b"\nendobj\n"
        xref = len(out)
        out += b"xref\n0 %d\n" % len(self.objects)
        out += b"0000000000 65535 f \n"
        for offset in offsets:
            out += b"%010d 00000 n \n" % offset
        out += b"trailer\n" + serialize(trailer) + b"\nstartxref\n%d\n%%%%EOF\n" % xref
        return bytes(out)


# ---------------------------------------------------------------------------------------------
# Fonts
# ---------------------------------------------------------------------------------------------

# Helvetica's advance widths for the printable ASCII range, in thousandths of the font size.
HELVETICA = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,  # space to /
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,  # 0 to ?
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,  # @ to O
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,  # P to _
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,  # ` to o
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,  # p to ~
]
# Helvetica-Bold's, for the same range.
HELVETICA_BOLD = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611,
    975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556,
    333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611,
    611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
]


class StandardFont:
    """One of the fourteen fonts a PDF reader supplies itself: named, not embedded."""

    def __init__(self, base, widths):
        self.base = base
        self.widths = widths

    def width(self, text, size):
        total = 0
        for c in text:
            code = ord(c) - 32
            # A letter outside the table (an accented one) is close to the width of "a".
            total += self.widths[code] if 0 <= code < len(self.widths) else 556
        return total * size / 1000.0

    def show(self, text):
        return serialize(text).decode("latin-1")

    def build(self, doc):
        return {
            "Type": Name("Font"),
            "Subtype": Name("Type1"),
            "BaseFont": Name(self.base),
            "Encoding": Name("WinAnsiEncoding"),
        }


def u16(data, at):
    return struct.unpack_from(">H", data, at)[0]


def i16(data, at):
    return struct.unpack_from(">h", data, at)[0]


def u32(data, at):
    return struct.unpack_from(">L", data, at)[0]


class TrueType:
    """A TrueType font, embedded as the subset of its glyphs the document's text uses."""

    def __init__(self, path):
        data = path.read_bytes()
        self.tables = {}
        for i in range(u16(data, 4)):
            tag, _, offset, length = struct.unpack_from(">4sLLL", data, 12 + 16 * i)
            self.tables[tag.decode("latin-1")] = data[offset : offset + length]
        head = self.tables["head"]
        self.units = u16(head, 18)
        self.bbox = struct.unpack_from(">hhhh", head, 36)
        hhea = self.tables["hhea"]
        self.ascent, self.descent = struct.unpack_from(">hh", hhea, 4)
        self.metrics = u16(hhea, 34)
        self.count = u16(self.tables["maxp"], 4)
        loca = self.tables["loca"]
        if i16(head, 50) == 1:
            self.loca = struct.unpack_from(">%dL" % (self.count + 1), loca)
        else:
            self.loca = [2 * v for v in struct.unpack_from(">%dH" % (self.count + 1), loca)]
        self.cmap = self.read_cmap()
        self.name = self.read_name(6)
        post = self.tables["post"]
        self.italic = struct.unpack_from(">l", post, 4)[0] / 65536.0
        self.fixed = u32(post, 12) != 0
        os2 = self.tables.get("OS/2", b"")
        self.cap = i16(os2, 88) if len(os2) >= 90 and u16(os2, 0) >= 2 else self.ascent
        self.used = {}  # glyph id -> the character it stands for

    def read_name(self, wanted):
        table = self.tables["name"]
        strings = u16(table, 4)
        for i in range(u16(table, 2)):
            platform, _, _, name, length, offset = struct.unpack_from(">6H", table, 6 + 12 * i)
            if platform == 3 and name == wanted:
                raw = table[strings + offset : strings + offset + length]
                return raw.decode("utf-16-be")
        raise ValueError("the font has no name %d" % wanted)

    def read_cmap(self):
        """Character to glyph id, from the font's Unicode subtable (format 4)."""
        table = self.tables["cmap"]
        for i in range(u16(table, 2)):
            platform, encoding, offset = struct.unpack_from(">HHL", table, 4 + 8 * i)
            if (platform, encoding) == (3, 1) and u16(table, offset) == 4:
                sub = table[offset:]
                break
        else:
            raise ValueError("the font has no format 4 Unicode cmap")
        segments = u16(sub, 6) // 2
        ends = 14
        starts = ends + 2 * segments + 2
        deltas = starts + 2 * segments
        ranges = deltas + 2 * segments
        mapping = {}
        for s in range(segments):
            start, end = u16(sub, starts + 2 * s), u16(sub, ends + 2 * s)
            delta, offset = u16(sub, deltas + 2 * s), u16(sub, ranges + 2 * s)
            for code in range(start, min(end, 0xFFFE) + 1):
                if offset == 0:
                    glyph = (code + delta) & 0xFFFF
                else:
                    glyph = u16(sub, ranges + 2 * s + offset + 2 * (code - start))
                    if glyph:
                        glyph = (glyph + delta) & 0xFFFF
                if glyph:
                    mapping[code] = glyph
        return mapping

    def advance(self, glyph):
        return u16(self.tables["hmtx"], 4 * min(glyph, self.metrics - 1))

    def glyphs(self, text):
        out = []
        for c in text:
            glyph = self.cmap.get(ord(c))
            if glyph is None:
                raise ValueError("%s has no glyph for %r" % (self.name, c))
            self.used.setdefault(glyph, c)
            out.append(glyph)
        return out

    def width(self, text, size):
        return sum(self.advance(g) for g in self.glyphs(text)) * size / self.units

    def show(self, text):
        return "<" + "".join("%04X" % g for g in self.glyphs(text)) + ">"

    def outline(self, glyph):
        return self.tables["glyf"][self.loca[glyph] : self.loca[glyph + 1]]

    def closure(self):
        """The glyphs to keep: the used ones, the missing-glyph shape, and the parts of any
        glyph that is composed from others."""
        keep = set()
        pending = [0] + list(self.used)
        while pending:
            glyph = pending.pop()
            if glyph in keep:
                continue
            keep.add(glyph)
            data = self.outline(glyph)
            if len(data) < 10 or i16(data, 0) >= 0:
                continue
            at = 10
            while True:
                flags, part = u16(data, at), u16(data, at + 2)
                pending.append(part)
                at += 4 + (4 if flags & 0x0001 else 2)
                if flags & 0x0008:
                    at += 2
                elif flags & 0x0040:
                    at += 4
                elif flags & 0x0080:
                    at += 8
                if not flags & 0x0020:
                    break
        return keep

    def subset(self):
        """The font program with only the kept glyphs' outlines, cut off after the last one.
        Glyph ids do not move, so the text's codes are the font's own glyph ids."""
        keep = self.closure()
        count = max(keep) + 1
        glyf = bytearray()
        offsets = []
        for glyph in range(count):
            offsets.append(len(glyf))
            if glyph in keep:
                glyf += self.outline(glyph)
                glyf += b"\0" * (-len(glyf) % 4)
        offsets.append(len(glyf))
        head = bytearray(self.tables["head"])
        struct.pack_into(">L", head, 8, 0)  # the checksum adjustment, filled in below
        struct.pack_into(">h", head, 50, 1)  # long offsets in `loca`
        maxp = bytearray(self.tables["maxp"])
        struct.pack_into(">H", maxp, 4, count)
        metrics = min(self.metrics, count)
        hhea = bytearray(self.tables["hhea"])
        struct.pack_into(">H", hhea, 34, metrics)
        hmtx = self.tables["hmtx"]
        bearings = 4 * self.metrics
        hmtx = hmtx[: 4 * metrics] + hmtx[bearings : bearings + 2 * (count - metrics)]
        tables = {
            "glyf": bytes(glyf),
            "head": bytes(head),
            "hhea": bytes(hhea),
            "hmtx": hmtx,
            "loca": struct.pack(">%dL" % len(offsets), *offsets),
            "maxp": bytes(maxp),
        }
        for tag in ("cvt ", "fpgm", "prep"):
            if tag in self.tables:
                tables[tag] = self.tables[tag]

        def checksum(data):
            data += b"\0" * (-len(data) % 4)
            return sum(struct.unpack(">%dL" % (len(data) // 4), data)) & 0xFFFFFFFF

        tags = sorted(tables)
        power = 1 << (len(tags).bit_length() - 1)
        out = bytearray(
            struct.pack(
                ">LHHHH",
                0x00010000,
                len(tags),
                16 * power,
                power.bit_length() - 1,
                16 * (len(tags) - power),
            )
        )
        offset = 12 + 16 * len(tags)
        body = bytearray()
        for tag in tags:
            data = tables[tag]
            out += struct.pack(">4sLLL", tag.encode("latin-1"), checksum(data), offset, len(data))
            padded = data + b"\0" * (-len(data) % 4)
            body += padded
            offset += len(padded)
        out += body
        # Where `head` landed: after the directory and the tables sorted before it.
        at = 12 + 16 * len(tags)
        at += sum(len(tables[t]) + (-len(tables[t]) % 4) for t in tags if t < "head")
        struct.pack_into(">L", out, at + 8, (0xB1B0AFBA - checksum(bytes(out))) & 0xFFFFFFFF)
        return bytes(out), len(keep)

    def build(self, doc):
        program, kept = self.subset()
        self.kept = kept
        self.size = len(program)
        scale = 1000.0 / self.units
        # A subset is named with six letters before the font's name; these come from its glyphs.
        digest = hashlib.md5(repr(sorted(self.used)).encode("ascii")).digest()
        base = "".join(chr(65 + b % 26) for b in digest[:6]) + "+" + self.name
        descriptor = doc.add(
            {
                "Type": Name("FontDescriptor"),
                "FontName": Name(base),
                "Flags": 32 | (1 if self.fixed else 0),
                "FontBBox": [round(v * scale) for v in self.bbox],
                "ItalicAngle": self.italic,
                "Ascent": round(self.ascent * scale),
                "Descent": round(self.descent * scale),
                "CapHeight": round(self.cap * scale),
                "StemV": 80,
                "FontFile2": doc.add(Stream(program, {"Length1": len(program)})),
            }
        )
        widths = []
        for glyph in sorted(self.used):
            widths += [glyph, [round(self.advance(glyph) * scale)]]
        descendant = doc.add(
            {
                "Type": Name("Font"),
                "Subtype": Name("CIDFontType2"),
                "BaseFont": Name(base),
                "CIDSystemInfo": {"Registry": "Adobe", "Ordering": "Identity", "Supplement": 0},
                "FontDescriptor": descriptor,
                "DW": 1000,
                "W": widths,
                "CIDToGIDMap": Name("Identity"),
            }
        )
        # Which character each glyph stands for: what makes the text selectable and searchable.
        pairs = [
            "<%04X> <%s>" % (glyph, self.used[glyph].encode("utf-16-be").hex().upper())
            for glyph in sorted(self.used)
        ]
        blocks = []
        for at in range(0, len(pairs), 100):
            block = pairs[at : at + 100]
            blocks.append("%d beginbfchar\n%s\nendbfchar" % (len(block), "\n".join(block)))
        cmap = (
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n"
            "/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n"
            "/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n"
            "1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n"
            + "\n".join(blocks)
            + "\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n"
        )
        return {
            "Type": Name("Font"),
            "Subtype": Name("Type0"),
            "BaseFont": Name(base),
            "Encoding": Name("Identity-H"),
            "DescendantFonts": [descendant],
            "ToUnicode": doc.add(Stream(cmap.encode("ascii"))),
        }


FONTS = {
    "F1": StandardFont("Helvetica", HELVETICA),
    "F2": StandardFont("Helvetica-Bold", HELVETICA_BOLD),
    "F3": StandardFont("Helvetica-Oblique", HELVETICA),
    "B": TrueType(ROOT / "resource" / "fonts" / "Bungee-Regular.ttf"),
    "P": TrueType(ROOT / "resource" / "fonts" / "Pacifico-Regular.ttf"),
    "S": TrueType(ROOT / "resource" / "fonts" / "SpecialElite-Regular.ttf"),
}

# ---------------------------------------------------------------------------------------------
# Pictures
# ---------------------------------------------------------------------------------------------


def jpeg(doc, path):
    """A photograph, stored as the JPEG data it already is. Returns (object, width, height)."""
    data = path.read_bytes()
    at = 2
    while at < len(data):
        marker, length = data[at + 1], u16(data, at + 2)
        if marker in (0xC0, 0xC1, 0xC2):
            height, width, parts = u16(data, at + 5), u16(data, at + 7), data[at + 9]
            break
        at += 2 + length
    else:
        raise ValueError("%s has no frame header" % path)
    spaces = {1: "DeviceGray", 3: "DeviceRGB"}
    return (
        doc.add(
            Stream(
                data,
                {
                    "Type": Name("XObject"),
                    "Subtype": Name("Image"),
                    "Width": width,
                    "Height": height,
                    "ColorSpace": Name(spaces[parts]),
                    "BitsPerComponent": 8,
                    "Filter": Name("DCTDecode"),
                },
            )
        ),
        width,
        height,
    )


def png(path):
    """The pixels of an 8-bit RGBA PNG: (width, height, rows of bytes)."""
    data = path.read_bytes()
    at = 8
    packed = b""
    while at < len(data):
        length, kind = u32(data, at), data[at + 4 : at + 8]
        body = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">LLBBBBB", body)
            if (depth, color, interlace) != (8, 6, 0):
                raise ValueError("%s is not a plain 8-bit RGBA picture" % path)
        elif kind == b"IDAT":
            packed += body
        at += 12 + length
    raw = zlib.decompress(packed)
    stride = 4 * width
    rows = []
    before = bytearray(stride)
    for y in range(height):
        kind = raw[y * (stride + 1)]
        row = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for x in range(stride):
            left = row[x - 4] if x >= 4 else 0
            up = before[x]
            corner = before[x - 4] if x >= 4 else 0
            if kind == 1:
                row[x] = (row[x] + left) & 255
            elif kind == 2:
                row[x] = (row[x] + up) & 255
            elif kind == 3:
                row[x] = (row[x] + (left + up) // 2) & 255
            elif kind == 4:
                estimate = left + up - corner
                a, b, c = abs(estimate - left), abs(estimate - up), abs(estimate - corner)
                nearest = left if a <= b and a <= c else up if b <= c else corner
                row[x] = (row[x] + nearest) & 255
        rows.append(row)
        before = row
    return width, height, rows


def masked(doc, path):
    """A picture with transparency, at half its size: the colors, stored without loss, and a
    mask of how much of the page shows through each pixel."""
    width, height, rows = png(path)
    colors = bytearray()
    alphas = bytearray()
    for y in range(0, height - 1, 2):
        for x in range(0, width - 1, 2):
            cells = [
                rows[y + dy][4 * (x + dx) : 4 * (x + dx) + 4] for dy in (0, 1) for dx in (0, 1)
            ]
            alpha = sum(c[3] for c in cells)
            for part in range(3):
                # A color counts for as much as its pixel shows, so clear pixels add no fringe.
                colors.append(sum(c[part] * c[3] for c in cells) // alpha if alpha else 0)
            alphas.append(alpha // 4)
    width, height = width // 2, height // 2
    base = {"Type": Name("XObject"), "Subtype": Name("Image"), "Width": width, "Height": height}
    mask = doc.add(
        Stream(bytes(alphas), dict(base, ColorSpace=Name("DeviceGray"), BitsPerComponent=8))
    )
    return doc.add(
        Stream(
            bytes(colors),
            dict(base, ColorSpace=Name("DeviceRGB"), BitsPerComponent=8, SMask=mask),
        )
    )


# A sixteen-by-sixteen picture of the logo's sunrise, one letter per pixel.
SUNRISE = [
    "nnnnnnnnnnnnnnnn",
    "nnnnnnnynnnnnnnn",
    "nnnnnnnynnnnnnnn",
    "nnynnnnnnnnnynnn",
    "nnnynnnnnnnynnnn",
    "nnnnnnyyyynnnnnn",
    "nnnnnyyyyyynnnnn",
    "nynnyyooooyynnyn",
    "nnnnyoooooooynnn",
    "nnnyoooooooooynn",
    "nnnyorrrrrrroynn",
    "nnnnnnnnnnnnnnnn",
    "nnoooooooooooonn",
    "nnnnnnnnnnnnnnnn",
    "nnnnoooooooonnnn",
    "nnnnnnnnnnnnnnnn",
]
SUNRISE_COLORS = {"n": "14324A", "y": "FFD447", "o": "F58A2A", "r": "E8501F"}

# A stencil, one bit per pixel: a star.
STAR = [
    "......#......",
    "......#......",
    ".....###.....",
    ".....###.....",
    "#############",
    ".###########.",
    "..#########..",
    "...#######...",
    "...#######...",
    "..####.####..",
    "..###...###..",
    ".##.......##.",
    ".#.........#.",
]


def indexed(doc):
    """A picture whose pixels are numbers into a table of four colors."""
    letters = list(SUNRISE_COLORS)
    table = bytes.fromhex("".join(SUNRISE_COLORS[c] for c in letters))
    data = bytes(letters.index(c) for row in SUNRISE for c in row)
    return doc.add(
        Stream(
            data,
            {
                "Type": Name("XObject"),
                "Subtype": Name("Image"),
                "Width": len(SUNRISE[0]),
                "Height": len(SUNRISE),
                "ColorSpace": [Name("Indexed"), Name("DeviceRGB"), len(letters) - 1, table],
                "BitsPerComponent": 8,
                "Interpolate": False,
            },
        )
    )


def stencil(doc):
    """A mask with no colors of its own: it is painted in whatever color is current."""
    data = bytearray()
    for row in STAR:
        bits = "".join("0" if c == "#" else "1" for c in row)
        bits += "1" * (-len(bits) % 8)
        data += int(bits, 2).to_bytes(len(bits) // 8, "big")
    return doc.add(
        Stream(
            bytes(data),
            {
                "Type": Name("XObject"),
                "Subtype": Name("Image"),
                "Width": len(STAR[0]),
                "Height": len(STAR),
                "ImageMask": True,
                "BitsPerComponent": 1,
                "Interpolate": False,
            },
        )
    )


def ramp(doc):
    """A row of 256 grays, which a reader stretches into a smooth band."""
    return doc.add(
        Stream(
            bytes(range(256)),
            {
                "Type": Name("XObject"),
                "Subtype": Name("Image"),
                "Width": 256,
                "Height": 1,
                "ColorSpace": Name("DeviceGray"),
                "BitsPerComponent": 8,
                "Interpolate": True,
            },
        )
    )


# ---------------------------------------------------------------------------------------------
# Colors, gradients and paths
# ---------------------------------------------------------------------------------------------

NAVY = (0.078, 0.196, 0.290)
INK = (0.13, 0.15, 0.20)
GRAY = (0.42, 0.45, 0.50)
RULE = (0.82, 0.84, 0.87)
PAPER = (0.96, 0.95, 0.92)
YELLOW = (1.0, 0.831, 0.278)
ORANGE = (0.961, 0.541, 0.165)
RED = (0.910, 0.314, 0.122)
BLUE = (0.145, 0.388, 0.922)
TEAL = (0.078, 0.722, 0.651)
PINK = (0.925, 0.282, 0.600)


def rgb(color):
    return " ".join(number(c) for c in color)


def blend(stops):
    """A function from 0..1 to a color that passes through each of `stops` in turn."""
    pieces = [
        {"FunctionType": 2, "Domain": [0, 1], "C0": list(a), "C1": list(b), "N": 1}
        for a, b in zip(stops, stops[1:])
    ]
    if len(pieces) == 1:
        return pieces[0]
    return {
        "FunctionType": 3,
        "Domain": [0, 1],
        "Functions": pieces,
        "Bounds": [i / len(pieces) for i in range(1, len(pieces))],
        "Encode": [0, 1] * len(pieces),
    }


def axial(doc, stops):
    """A gradient along a line, defined on the unit square: left to right."""
    return doc.add(
        {
            "ShadingType": 2,
            "ColorSpace": Name("DeviceRGB"),
            "Coords": [0, 0, 1, 0],
            "Function": blend(stops),
            "Extend": [True, True],
        }
    )


def radial(doc, stops):
    """A gradient between two circles on the unit square: a lit sphere."""
    return doc.add(
        {
            "ShadingType": 3,
            "ColorSpace": Name("DeviceRGB"),
            "Coords": [0.38, 0.64, 0.02, 0.5, 0.5, 0.5],
            "Function": blend(stops),
            "Extend": [True, True],
        }
    )


def op(template, *values):
    """A piece of page content: `template` with each `{}` filled in, numbers as PDF writes them."""
    return template.format(*(v if isinstance(v, str) else number(v) for v in values))


def rect(x, y, w, h):
    """The path of a rectangle."""
    return op("{} {} {} {} re", x, y, w, h)


def tiling(doc, drawing, size):
    """A pattern: a small drawing that repeats every `size` points to fill a shape."""
    return doc.add(
        Stream(
            drawing.encode("ascii"),
            {
                "Type": Name("Pattern"),
                "PatternType": 1,
                "PaintType": 1,
                "TilingType": 1,
                "BBox": [0, 0, size, size],
                "XStep": size,
                "YStep": size,
                "Resources": {},
            },
        )
    )


def rounded(x, y, w, h, r):
    """The path of a rectangle with rounded corners, starting at its bottom-left."""
    k = r * 0.5523
    points = [
        ("m", x + r, y),
        ("l", x + w - r, y),
        ("c", x + w - r + k, y, x + w, y + r - k, x + w, y + r),
        ("l", x + w, y + h - r),
        ("c", x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h),
        ("l", x + r, y + h),
        ("c", x + r - k, y + h, x, y + h - r + k, x, y + h - r),
        ("l", x, y + r),
        ("c", x, y + r - k, x + r - k, y, x + r, y),
    ]
    return " ".join(" ".join(number(v) for v in p[1:]) + " " + p[0] for p in points) + " h"


def circle(cx, cy, r):
    return rounded(cx - r, cy - r, 2 * r, 2 * r, r)


# ---------------------------------------------------------------------------------------------
# Pages
# ---------------------------------------------------------------------------------------------

MARGIN = 60.0
BODY = 11.5
LEADING = 16.5


class Page:
    """One page being laid out: a cursor that moves down as content is added."""

    def __init__(self, width=612.0, height=792.0):
        self.width = width
        self.height = height
        self.y = height - MARGIN
        self.ops = []
        self.lines = []  # (x, baseline, text, font, size) of every body line
        self.annotations = []

    def op(self, template, *values):
        self.ops.append(op(template, *values))

    def add(self, *ops):
        self.ops.extend(ops)

    def text(self, x, y, font, size, text, color=INK, extra=""):
        self.add(
            "BT %s rg /%s %s Tf %s%s %s Td %s Tj ET"
            % (rgb(color), font, number(size), extra, number(x), number(y), FONTS[font].show(text))
        )

    def heading(self, text):
        """A page's title, in Bungee over a short rule."""
        self.y -= 30
        self.text(MARGIN, self.y, "B", 27, text, NAVY)
        self.y -= 12
        self.op("q {} rg {} f Q", rgb(ORANGE), rect(MARGIN, self.y, 64, 4))
        self.y -= 8
        return self.y + 54

    def subheading(self, text):
        self.y -= 22
        self.text(MARGIN, self.y, "F2", 12.5, text, NAVY)
        self.y -= 3
        return self.y + 22

    def paragraph(self, text, indent=0.0, right=0.0, font="F1"):
        limit = self.width - 2 * MARGIN - indent - right
        line = ""
        for word in text.split():
            candidate = word if not line else line + " " + word
            if FONTS[font].width(candidate, BODY) > limit and line:
                self.line(line, indent, font)
                line = word
            else:
                line = candidate
        if line:
            self.line(line, indent, font)
        self.y -= 7

    def line(self, text, indent=0.0, font="F1"):
        self.y -= LEADING
        x = MARGIN + indent
        self.text(x, self.y, font, BODY, text)
        self.lines.append((x, self.y, text, font, BODY))

    def caption(self, x, y, text, width=None):
        """Small gray text under a figure, wrapped to `width` when one is given."""
        lines = [""]
        for word in text.split():
            candidate = word if not lines[-1] else lines[-1] + " " + word
            if width and FONTS["F1"].width(candidate, 8.5) > width and lines[-1]:
                lines.append(word)
            else:
                lines[-1] = candidate
        for index, line in enumerate(lines):
            self.text(x, y - 11 * index, "F1", 8.5, line, GRAY)
        return y - 11 * (len(lines) - 1)

    def image(self, name, x, y, w, h):
        self.add(
            "q %s 0 0 %s %s %s cm /%s Do Q"
            % (number(w), number(h), number(x), number(y), name)
        )

    def shade(self, name, x, y, w, h, path):
        """Fill `path` with a gradient stretched over the box x, y, w, h."""
        self.add(
            "q %s W n %s 0 0 %s %s %s cm /%s sh Q"
            % (path, number(w), number(h), number(x), number(y), name)
        )

    def footer(self, index, count):
        text = "Inside a PDF, page %d of %d" % (index, count)
        self.text((self.width - FONTS["F1"].width(text, 8.5)) / 2, 34, "F1", 8.5, text, GRAY)

    def find(self, phrase):
        """The box of `phrase` where it sits on one line: (left, bottom, right, top)."""
        for x, baseline, text, font, size in self.lines:
            at = text.find(phrase)
            if at >= 0:
                left = x + FONTS[font].width(text[:at], size)
                right = left + FONTS[font].width(phrase, size)
                return (left, baseline - 3.0, right, baseline + size - 2.0)
        raise ValueError("no line holds %r" % phrase)

    def link(self, phrase, target):
        """Make `phrase` a link: `target` is a page destination or a web address."""
        left, bottom, right, top = self.find(phrase)
        self.add(
            "q %s RG 0.6 w %s %s m %s %s l S Q"
            % (rgb(BLUE), number(left), number(bottom + 1.5), number(right), number(bottom + 1.5))
        )
        value = {
            "Type": Name("Annot"),
            "Subtype": Name("Link"),
            "Rect": [left, bottom, right, top],
            "Border": [0, 0, 0],
        }
        if isinstance(target, str):
            value["A"] = {"Type": Name("Action"), "S": Name("URI"), "URI": target}
        else:
            value["Dest"] = target
        self.annotations.append(value)


def build():
    doc = Document()
    font_refs = {name: doc.reserve() for name in FONTS}
    pictures = ROOT / "resource" / "assets" / "nasa" / "pictures"
    earth, _, _ = jpeg(doc, pictures / "GSFC_20171208_Archive_e001386.jpg")
    nebula, nebula_w, nebula_h = jpeg(doc, pictures / "carina_nebula.jpg")
    images = {
        "Earth": earth,
        "Nebula": nebula,
        "Logo": masked(doc, ROOT / "resource" / "images" / "day_logo.png"),
        "Sunrise": indexed(doc),
        "Star": stencil(doc),
        "Ramp": ramp(doc),
    }
    shadings = {
        "Dawn": axial(doc, [NAVY, (0.36, 0.22, 0.45), RED, ORANGE, YELLOW]),
        "Sea": axial(doc, [BLUE, TEAL]),
        "Sun": radial(doc, [(1.0, 0.97, 0.80), YELLOW, ORANGE, RED]),
        "Mars": radial(doc, [(1.0, 0.80, 0.62), (0.80, 0.36, 0.20), (0.36, 0.13, 0.09)]),
    }
    states = {
        "Half": doc.add({"Type": Name("ExtGState"), "ca": 0.55, "CA": 0.55}),
        "Faint": doc.add({"Type": Name("ExtGState"), "ca": 0.18}),
        "Multiply": doc.add({"Type": Name("ExtGState"), "BM": Name("Multiply")}),
        "Screen": doc.add({"Type": Name("ExtGState"), "BM": Name("Screen")}),
    }
    # Two patterns: a dot on a tint, and stripes.
    dot = circle(5, 5, 2.6)
    dots = tiling(
        doc,
        op("{} rg 0 0 10 10 re f {} rg {} f", rgb((1.0, 0.95, 0.82)), rgb(ORANGE), dot),
        10,
    )
    stripes = tiling(
        doc,
        op(
            "{} rg 0 0 8 8 re f {} RG 2.2 w -2 -2 m 10 10 l S -2 6 m 2 10 l S 6 -2 m 10 2 l S",
            rgb((0.86, 0.95, 0.94)),
            rgb(TEAL),
        ),
        8,
    )
    resources = doc.add(
        {
            "Font": font_refs,
            "XObject": images,
            "Shading": shadings,
            "ExtGState": states,
            "Pattern": {"Dots": dots, "Stripes": stripes},
        }
    )
    pages_ref = doc.reserve()
    pages = []
    outline = []  # (title, page index, top)

    # --- Page 1: the cover ---------------------------------------------------------------------
    page = Page()
    pages.append(page)
    band = 250.0
    floor = page.height - band
    page.shade("Dawn", 0, floor, page.width, band, rect(0, floor, page.width, band))
    # The sun's light: a soft disc behind the logo, lightening what is under it.
    glow = circle(page.width - 150, page.height - 125, 118)
    page.op("q /Screen gs /Faint gs 1 1 1 rg {} f Q", glow)
    page.image("Logo", page.width - 222, page.height - 197, 144, 144)
    page.text(MARGIN, page.height - 118, "B", 46, "INSIDE", (1, 1, 1))
    page.text(MARGIN, page.height - 166, "B", 46, "A PDF", YELLOW)
    page.text(MARGIN + 2, page.height - 206, "P", 22, "a tour in five pages", (1, 1, 1))
    page.y = page.height - band - 18
    page.paragraph(
        "This is the document the Showcase's PDF page opens. A PDF describes pages exactly: "
        "where each letter sits, which font draws it, every picture and every line. That is "
        "why a document looks the same wherever it is opened, and why a reader has a good "
        "deal to understand before it can draw one."
    )
    page.paragraph(
        "Each page here shows one kind of thing a PDF can hold. The viewer drawing them is "
        "day-piece-pdf, a Day piece built on Hayro, a PDF renderer written in Rust. The same "
        "code draws the pages on every platform Day runs on, the web included."
    )
    contents_top = page.subheading("In this tour")
    contents = [
        ("Text and fonts", 1, "letters set in fonts the file carries"),
        ("Pictures", 2, "photographs, transparency and pixels"),
        ("Drawing", 3, "lines, curves, gradients and patterns"),
        ("A wider page", 4, "a page of another shape, with a chart"),
    ]
    for title, target, about in contents:
        page.line("%s, page %d: %s" % (title, target + 1, about), indent=12.0)
    page.y -= 7
    page.paragraph(
        "Each title in that list is a link, and so is the address daybrite.dev, where there "
        "is more about Day. Scroll, turn the page, or zoom in: the pages are drawn again at "
        "each size, so small print stays sharp."
    )
    page.paragraph(
        "A script in the Showcase's repository writes this file from the fonts and pictures "
        "the app already carries. Open any other PDF with the Open button above the page."
    )
    outline.append(("Inside a PDF", 0, page.height))
    outline.append(("In this tour", 0, contents_top))

    # --- Page 2: text and fonts ----------------------------------------------------------------
    page = Page()
    pages.append(page)
    outline.append(("Text and fonts", 1, page.heading("TEXT AND FONTS")))
    page.paragraph(
        "A PDF can carry the fonts its text is set in, so the text looks right on a machine "
        "that has never seen them. To stay small it carries only the letters the text uses: "
        "a subset of each font. This file carries subsets of three."
    )
    samples = [
        (
            "B", 21, "BUNGEE FOR SIGNS & HEADLINES", NAVY,
            "Bungee, by David Jonathan Ross. SIL Open Font License 1.1.",
        ),
        (
            "P", 23, "Pacifico, a brush script that joins up", RED,
            "Pacifico, by Vernon Adams and others. SIL Open Font License 1.1.",
        ),
        (
            "S", 17, "Special Elite: a typewriter, 0123456789", INK,
            "Special Elite, by Astigmatic. Apache License 2.0.",
        ),
    ]
    sample_rows = []
    for font, size, text, color, credit in samples:
        page.y -= size + 13
        page.text(MARGIN, page.y, font, size, text, color)
        # The script's descenders reach well below its baseline.
        page.y -= 21 if font == "P" else 13
        sample_rows.append((font, page.y, credit))
    page.y -= 10
    page.paragraph(
        "These paragraphs are set in Helvetica, one of fourteen fonts that every PDF reader "
        "supplies itself, so a file can name them without carrying them. Letters with accents "
        "come from the same fonts:"
    )
    page.y -= LEADING
    accents = "café, naïve, Zürich, ¿qué tal?, façade, smørrebrød"
    page.text(MARGIN + 12, page.y, "F3", BODY, accents)
    page.text(MARGIN + 300, page.y, "P", 15, "déjà vu, piñata", RED)
    page.y -= 7
    page.subheading("More than filling letters in")
    page.paragraph(
        "Letters are shapes like any other, so a PDF can outline them, space them out, turn "
        "them, or paint them with a gradient."
    )
    row = page.y - 46
    page.op(
        "q 1.2 w {} RG BT /B 30 Tf 1 Tr {} {} Td {} Tj ET Q",
        rgb(BLUE), MARGIN, row, FONTS["B"].show("OUTLINE"),
    )
    page.op(
        "q 0.9 w {} RG BT {} rg /B 30 Tf 2 Tr {} {} Td {} Tj ET Q",
        rgb(NAVY), rgb(YELLOW), MARGIN + 196, row, FONTS["B"].show("BOTH"),
    )
    # Text as a clipping path: the gradient shows only inside the letters.
    clip_x = MARGIN + 322
    clip_w = FONTS["B"].width("SUNRISE", 30)
    page.op(
        "q BT /B 30 Tf 7 Tr {} {} Td {} Tj ET {} 0 0 40 {} {} cm /Dawn sh Q",
        clip_x, row, FONTS["B"].show("SUNRISE"), clip_w, clip_x, row - 6,
    )
    page.caption(MARGIN, row - 16, "Stroked only")
    page.caption(MARGIN + 196, row - 16, "Filled and stroked")
    page.caption(clip_x, row - 16, "Used to clip a gradient")
    row -= 62
    page.op(
        "q BT {} rg /S 15 Tf 6 Tc {} {} Td {} Tj ET Q",
        rgb(INK), MARGIN, row, FONTS["S"].show("spaced out"),
    )
    page.op(
        "q BT {} rg /F2 15 Tf 150 Tz {} {} Td (stretched) Tj ET Q", rgb(TEAL), MARGIN + 196, row
    )
    # Three copies of a word, each turned about the dot they fan out from.
    fan_x, fan_y = clip_x + 4, row - 12
    page.add("q %s rg %s f Q" % (rgb(NAVY), circle(fan_x, fan_y, 2.5)))
    for step, color in enumerate((TEAL, (0.49, 0.36, 0.62), PINK)):
        angle = math.radians(-28 + 28 * step)
        # The word starts a little way out along its ray, and sits astride it.
        start_x = fan_x + 24 * math.cos(angle) + 5 * math.sin(angle)
        start_y = fan_y + 24 * math.sin(angle) - 5 * math.cos(angle)
        page.add(
            "BT %s rg /P 15 Tf %s %s %s %s %s %s Tm %s Tj ET"
            % (
                rgb(color),
                number(math.cos(angle)),
                number(math.sin(angle)),
                number(-math.sin(angle)),
                number(math.cos(angle)),
                number(start_x),
                number(start_y),
                FONTS["P"].show("turned"),
            )
        )
    page.caption(MARGIN, row - 18, "Letter spacing")
    page.caption(MARGIN + 196, row - 18, "Horizontal scaling")
    page.caption(clip_x, row - 70, "Turned about a point")
    page.y = row - 82
    page.paragraph(
        "Whatever is done to its shape, text in a PDF is still text. Each subset says which "
        "character every glyph stands for, so the words on this page can be selected, copied "
        "and searched, the fancy ones too."
    )

    # --- Page 3: pictures ----------------------------------------------------------------------
    page = Page()
    pages.append(page)
    outline.append(("Pictures", 2, page.heading("PICTURES")))
    page.paragraph(
        "A photograph is usually stored in a PDF as JPEG, the same data a camera writes, and "
        "the reader decodes it when the page is drawn. A picture is placed with a matrix, so "
        "it can be scaled, turned, or shown through a shape."
    )
    top = page.y - 10
    side = 232.0
    page.image("Earth", MARGIN, top - side, side, side)
    page.caption(MARGIN, top - side - 13, "Blue Marble 2012. NASA (GSFC). A 512 by 512 JPEG.", side)
    # The second photograph shows through a rounded shape, with a border drawn over its edge.
    wide = page.width - 2 * MARGIN - side - 22
    tall = wide * nebula_h / nebula_w
    nx = MARGIN + side + 22
    frame = rounded(nx, top - tall, wide, tall, 18)
    page.op("q {} W n {} 0 0 {} {} {} cm /Nebula Do Q", frame, wide, tall, nx, top - tall)
    page.add("q %s RG 1.5 w %s S Q" % (rgb(NAVY), frame))
    below = page.caption(
        nx,
        top - tall - 13,
        "The Carina Nebula, seen by Webb's NIRCam. NASA, ESA, CSA, STScI. "
        "Clipped to a rounded shape.",
        wide,
    )
    # The same photograph again, small and turned, clipped to a circle: one copy, drawn twice.
    cx, cy, r = nx + 42, below - 52, 36
    small_h = 2.6 * r
    small_w = small_h * nebula_w / nebula_h
    page.op(
        "q {} W n 1 0 0 1 {} {} cm 0.866 0.5 -0.5 0.866 0 0 cm {} 0 0 {} {} {} cm /Nebula Do Q",
        circle(cx, cy, r), cx, cy, small_w, small_h, -small_w / 2, -small_h / 2,
    )
    page.add("q %s RG 1.5 w %s S Q" % (rgb(NAVY), circle(cx, cy, r)))
    page.caption(
        cx + r + 12,
        cy + 8,
        "The same picture, stored once and drawn again: turned and shown through a circle.",
        wide - 2 * r - 14,
    )
    page.y = top - side - 34
    page.subheading("Without loss, and with transparency")
    page.paragraph(
        "Drawings and screenshots are stored without loss. A picture can carry a mask that "
        "says how much of the page shows through each pixel, so its edges stay smooth on "
        "whatever lies behind it."
    )
    top = page.y - 8
    tile = 118.0
    # A checkerboard, then the logo over it: the squares show through its rounded corners.
    check = tile / 8
    cells = []
    for row_index in range(8):
        for column in range(8):
            if (row_index + column) % 2 == 0:
                cell_x, cell_y = MARGIN + column * check, top - tile + row_index * check
                cells.append(rect(cell_x, cell_y, check, check))
    page.op(
        "q 1 1 1 rg {} f {} rg {} f Q",
        rect(MARGIN, top - tile, tile, tile), rgb((0.80, 0.82, 0.86)), " ".join(cells),
    )
    page.image("Logo", MARGIN + 7, top - tile + 7, tile - 14, tile - 14)
    page.caption(MARGIN, top - tile - 13, "The Day logo with its mask, over a checkerboard.", tile)
    x = MARGIN + tile + 20
    page.image("Sunrise", x, top - tile, tile, tile)
    page.caption(
        x,
        top - tile - 13,
        "Sixteen pixels square. Each is a number into a table of four colors.",
        tile,
    )
    x += tile + 20
    page.add("q %s rg %s f Q" % (rgb(NAVY), rounded(x, top - tile, tile, tile, 10)))
    for index, color in enumerate((YELLOW, ORANGE, TEAL, PINK)):
        cell = (tile - 30) / 2
        px = x + 10 + (index % 2) * (cell + 10)
        py = top - tile + 10 + (1 - index // 2) * (cell + 10)
        page.op("q {} rg {} 0 0 {} {} {} cm /Star Do Q", rgb(color), cell, cell, px, py)
    page.caption(x, top - tile - 13, "A stencil: one bit per pixel, painted in any color.", tile)
    x += tile + 20
    rest = page.width - MARGIN - x
    page.image("Ramp", x, top - tile, rest, tile)
    page.op("q {} RG 0.6 w {} S Q", rgb(GRAY), rect(x, top - tile, rest, tile))
    page.caption(x, top - tile - 13, "256 grays in a row, stretched.", rest)

    # --- Page 4: drawing -----------------------------------------------------------------------
    page = Page()
    pages.append(page)
    outline.append(("Drawing", 3, page.heading("DRAWING")))
    page.paragraph(
        "Everything else on a page is made of paths: straight lines and curves that are "
        "stroked, filled, or used to clip what is drawn after them. They are stored as "
        "geometry, so they stay sharp at any zoom."
    )
    column = (page.width - 2 * MARGIN - 2 * 22) / 3
    box = 132.0

    def cell(index):
        """The bottom-left corner of figure `index` in a grid of three columns."""
        col, line = index % 3, index // 3
        return MARGIN + col * (column + 22), page.y - 14 - box - line * (box + 44)

    def panel(index, title):
        x, y = cell(index)
        page.add("q %s rg %s f Q" % (rgb(PAPER), rounded(x, y, column, box, 10)))
        page.caption(x, y - 13, title, column)
        return x, y

    # 1. Strokes: widths, dashes, and the three ways a line can end.
    x, y = panel(0, "Stroke widths, dashes and line ends")
    strokes = [  # width, dash pattern, line end
        (0.5, "[] 0", 0),
        (1.5, "[6 3] 0", 0),
        (3, "[1 6] 0", 1),
        (5, "[10 4 2 4] 0", 0),
        (8, "[] 0", 1),
        (8, "[] 0", 2),
    ]
    for index, (width, dash, cap) in enumerate(strokes):
        ly = y + box - 18 - index * 19.5
        page.op(
            "q {} RG {} w {} d {} J {} {} m {} {} l S Q",
            rgb(NAVY if index % 2 else BLUE), width, dash, cap, x + 18, ly, x + column - 18, ly,
        )
    # 2. Corners: how two lines join.
    x, y = panel(1, "Mitered, rounded and beveled corners")
    for index in range(3):
        left = x + 14 + index * (column - 28) / 3
        span = (column - 28) / 3 - 8
        page.op(
            "q {} RG 8 w {} j {} {} m {} {} l {} {} l S Q",
            rgb(RED), index, left, y + 26, left + span / 2, y + box - 44, left + span, y + 26,
        )
    # 3. Curves: a flower of Bezier petals, filled with the rule that leaves the overlaps open.
    x, y = panel(2, "Curves, and a fill that leaves overlaps open")
    cx, cy = x + column / 2, y + box / 2
    petals = []
    for index in range(8):
        a = math.radians(45 * index)
        b1, b2 = a - 0.75, a + 0.75
        # Out along one side of the petal to its tip, and back along the other.
        tip_x, tip_y = cx + 52 * math.cos(a), cy + 52 * math.sin(a)
        petals.append(
            op(
                "{} {} m {} {} {} {} {} {} c {} {} {} {} {} {} c",
                cx, cy,
                cx + 40 * math.cos(b1), cy + 40 * math.sin(b1),
                tip_x + 12 * math.cos(b1), tip_y + 12 * math.sin(b1),
                cx + 50 * math.cos(a), cy + 50 * math.sin(a),
                tip_x + 12 * math.cos(b2), tip_y + 12 * math.sin(b2),
                cx + 40 * math.cos(b2), cy + 40 * math.sin(b2),
                cx, cy,
            )
        )
    page.add("q %s rg %s RG 1 w %s B* Q" % (rgb(PINK), rgb(NAVY), " ".join(petals)))
    # 4. Gradients: along a line, and between two circles.
    x, y = panel(3, "Gradients along a line and around a point")
    sea = (x + 14, y + 16, column / 2 - 20, box - 32)
    page.shade("Sea", *sea, rounded(*sea, 8))
    ball = min(column / 2 - 18, box - 32)
    sun = circle(x + column - 14 - ball / 2, y + box / 2, ball / 2)
    page.shade("Sun", x + column - 14 - ball, y + (box - ball) / 2, ball, ball, sun)
    # 5. Transparency: three discs that let each other show through.
    x, y = panel(4, "Shapes that show through one another")
    cx, cy = x + column / 2, y + box / 2 - 4
    for color, angle in ((RED, 90), (BLUE, 210), (YELLOW, 330)):
        a = math.radians(angle)
        disc = circle(cx + 24 * math.cos(a), cy + 24 * math.sin(a), 36)
        page.op("q /Half gs {} rg {} f Q", rgb(color), disc)
    # 6. Patterns: a small drawing repeated to fill a shape.
    x, y = panel(5, "Patterns: a small drawing, repeated")
    page.add("q /Pattern cs /Dots scn %s f Q" % circle(x + 42, y + box / 2, 32))
    star = []
    for index in range(10):
        a = math.radians(90 + 36 * index)
        reach = 36 if index % 2 == 0 else 15
        px = x + column - 40 + reach * math.cos(a)
        py = y + box / 2 - 3 + reach * math.sin(a)
        star.append(op("{} {} {}", px, py, "m" if index == 0 else "l"))
    page.add("q /Pattern cs /Stripes scn %s RG 1.2 w %s h B Q" % (rgb(TEAL), " ".join(star)))
    page.y = cell(3)[1] - 34
    page.subheading("Blending")
    page.paragraph(
        "A shape can also be mixed with what is under it. The band below is drawn twice over "
        "the same gradient: plainly on the left, and multiplied with it on the right, the way "
        "a highlighter marks paper."
    )
    top = page.y - 8
    width = page.width - 2 * MARGIN
    page.shade("Dawn", MARGIN, top - 56, width, 56, rounded(MARGIN, top - 56, width, 56, 10))
    page.text(MARGIN + 18, top - 36, "B", 20, "PLAIN", (1, 1, 1))
    page.text(MARGIN + width / 2 + 18, top - 36, "B", 20, "MULTIPLIED", (1, 1, 1))
    page.op("q {} rg {} f Q", rgb(YELLOW), rect(MARGIN + 10, top - 42, width / 2 - 24, 22))
    page.op(
        "q /Multiply gs {} rg {} f Q",
        rgb(YELLOW), rect(MARGIN + width / 2 + 10, top - 42, width / 2 - 20, 22),
    )
    page.text(MARGIN + 18, top - 36, "B", 20, "PLAIN", NAVY)

    # --- Page 5: a wider page ------------------------------------------------------------------
    page = Page(792.0, 612.0)
    pages.append(page)
    outline.append(("A wider page", 4, page.heading("A WIDER PAGE")))
    page.paragraph(
        "The pages of one file need not match. This one lies on its side to make room for a "
        "chart, which is drawn from the same lines, shapes and letters as everything before it."
    )
    planets = [
        ("Mercury", 4879), ("Venus", 12104), ("Earth", 12756), ("Mars", 6792),
        ("Jupiter", 142984), ("Saturn", 120536), ("Uranus", 51118), ("Neptune", 49528),
    ]
    chart_top = page.y - 30
    left, right = MARGIN + 62, page.width - MARGIN - 250
    row_height = 26.0
    page.text(MARGIN, chart_top + 12, "F2", 10, "Diameter at the equator, in kilometers", NAVY)
    chart_bottom = chart_top - row_height * len(planets)
    for tick in range(0, 150001, 50000):
        tx = left + (right - left) * tick / 150000.0
        page.op("q {} RG 0.5 w {} {} m {} {} l S Q", rgb(RULE), tx, chart_top, tx, chart_bottom - 4)
        label = "{:,}".format(tick)
        page.text(tx - FONTS["F1"].width(label, 8) / 2, chart_bottom - 16, "F1", 8, label, GRAY)
    for index, (name, diameter) in enumerate(planets):
        by = chart_top - row_height * (index + 1) + 6
        length = max((right - left) * diameter / 150000.0, 2)
        page.text(MARGIN, by + 4, "F1", 10, name)
        bar = rounded(left, by, length, 14, min(3, length / 2))
        page.shade("Sea" if diameter < 30000 else "Dawn", left, by, right - left, 14, bar)
        label = "{:,}".format(diameter)
        page.text(left + length + 6, by + 4, "S", 9, label, GRAY)
    # Beside the chart: the Earth again, small, with a note about what a reader reuses.
    px = right + 64
    earth_size = 118.0
    # The planet's disc is 87% of the photograph's width; the clip leaves out the black sky.
    disc = 0.87 * earth_size
    mars_size = disc * 6792 / 12756
    middle = chart_top - earth_size / 2
    globe = circle(px + earth_size / 2, middle, disc / 2)
    page.op(
        "q {} W n {} 0 0 {} {} {} cm /Earth Do Q",
        globe, earth_size, earth_size, px, chart_top - earth_size,
    )
    mx = px + earth_size + 8
    mars = circle(mx + mars_size / 2, middle, mars_size / 2)
    page.shade("Mars", mx, middle - mars_size / 2, mars_size, mars_size, mars)
    page.caption(
        px,
        chart_top - earth_size - 14,
        "The Earth from page 3, drawn again, with a painted Mars beside it at the same scale. "
        "A file stores a picture once, however often it is drawn.",
        186,
    )
    page.y = chart_bottom - 34
    page.subheading("Notes and links")
    page.paragraph(
        "This sentence was highlighted when the file was written, and a note sits in the margin "
        "beside it. Both are remarks that lie on top of the page without changing it."
    )
    page.paragraph(
        "Links work on this page too: one goes back to the first page, and one goes to "
        "daybrite.dev."
    )
    page.y -= 2
    credits = [
        "Pictures: NASA Image and Video Library, images.nasa.gov. Blue Marble 2012: NASA (GSFC). "
        "Carina Nebula: NASA, ESA, CSA, STScI.",
        "Fonts: Bungee and Pacifico, SIL Open Font License 1.1. Special Elite, Apache License 2.0. "
        "Diameters: NASA planetary fact sheets.",
    ]
    for index, credit in enumerate(credits):
        page.text(MARGIN, page.y - 10 - 11 * index, "F1", 8.5, credit, GRAY)

    # Where a link lands: a page, with this point at the top of the window.
    page_refs = [doc.reserve() for _ in pages]

    def destination(index, top):
        return [page_refs[index], Name("XYZ"), 0, top, None]

    first = pages[0]
    for title, target, _ in contents:
        first.link(title, destination(target, pages[target].height))
    first.link("daybrite.dev", "https://daybrite.dev")
    last = pages[4]
    last.link("back to the first page", destination(0, first.height))
    last.link("daybrite.dev", "https://daybrite.dev")

    # The highlight on the last page. Its appearance multiplies with the page, so the text
    # under it stays readable.
    marked = "This sentence was highlighted when the file was written"
    left, bottom, right, top = last.find(marked)
    appearance = doc.add(
        Stream(
            op(
                "/Multiply gs 1 0.84 0 rg {} f", rect(left, bottom, right - left, top - bottom)
            ).encode("ascii"),
            {
                "Type": Name("XObject"),
                "Subtype": Name("Form"),
                "BBox": [left, bottom, right, top],
                "Resources": {"ExtGState": {"Multiply": states["Multiply"]}},
            },
        )
    )
    last.annotations.append(
        {
            "Type": Name("Annot"),
            "Subtype": Name("Highlight"),
            "Rect": [left, bottom, right, top],
            "QuadPoints": [left, top, right, top, left, bottom, right, bottom],
            "C": [1, 0.84, 0],
            "F": 4,
            "T": "The Daybrite Project",
            "Contents": marked,
            "AP": {"N": appearance},
        }
    )
    # The note beside it: a sheet of yellow paper with three lines of writing.
    sheet = doc.add(
        Stream(
            b"1 0.84 0 rg 0.55 0.42 0 RG 1 w 0.5 0.5 19 19 re B "
            b"4 14.5 m 16 14.5 l 4 10 m 16 10 l 4 5.5 m 12 5.5 l S",
            {
                "Type": Name("XObject"),
                "Subtype": Name("Form"),
                "BBox": [0, 0, 20, 20],
                "Resources": {},
            },
        )
    )
    last.annotations.append(
        {
            "Type": Name("Annot"),
            "Subtype": Name("Text"),
            "Rect": [30, top - 18, 50, top + 2],
            "C": [1, 0.84, 0],
            "F": 4,
            "Name": Name("Comment"),
            "T": "The Daybrite Project",
            "Contents": "A note looks like this. Its text is kept in the file.",
            "AP": {"N": sheet},
        }
    )

    # The credit under each font sample says how much of the font the file carries, which is
    # known only now that every page's text is laid out. The credits are set in Helvetica, so
    # they add no glyphs themselves.
    for font, y, credit in sample_rows:
        face = FONTS[font]
        kept = len(face.closure())
        note = "%s This file carries %d of its %d glyphs." % (credit, kept, face.count)
        pages[1].text(MARGIN, y, "F1", 8.5, note, GRAY)
    for name, ref in font_refs.items():
        doc.objects[ref] = FONTS[name].build(doc)

    count = len(pages)
    for index, page in enumerate(pages):
        page.footer(index + 1, count)
        value = {
            "Type": Name("Page"),
            "Parent": pages_ref,
            "MediaBox": [0, 0, page.width, page.height],
            "Resources": resources,
            "Contents": doc.add(Stream("\n".join(page.ops).encode("latin-1"))),
        }
        if page.annotations:
            value["Annots"] = [doc.add(a) for a in page.annotations]
        doc.objects[page_refs[index]] = value
    doc.objects[pages_ref] = {"Type": Name("Pages"), "Kids": page_refs, "Count": count}

    # The outline: one entry for each page's title, and the tour's list under the first.
    root = doc.reserve()
    refs = [doc.reserve() for _ in outline]
    tops = [i for i in range(len(outline)) if i != 1]
    for i, (title, index, top) in enumerate(outline):
        value = {"Title": title, "Dest": destination(index, top)}
        if i == 1:
            value["Parent"] = refs[0]
        else:
            value["Parent"] = root
            at = tops.index(i)
            if at > 0:
                value["Prev"] = refs[tops[at - 1]]
            if at + 1 < len(tops):
                value["Next"] = refs[tops[at + 1]]
            if i == 0:
                value.update({"First": refs[1], "Last": refs[1], "Count": 1})
        doc.objects[refs[i]] = value
    doc.objects[root] = {
        "Type": Name("Outlines"),
        "First": refs[tops[0]],
        "Last": refs[tops[-1]],
        "Count": len(outline),
    }
    catalog = doc.add({"Type": Name("Catalog"), "Pages": pages_ref, "Outlines": root})
    info = doc.add(
        {
            "Title": "Inside a PDF",
            "Author": "The Daybrite Project",
            "Subject": "A tour of what a PDF holds, in five pages",
            "Creator": "Day-Showcase scripts/sample-pdf.py",
            "CreationDate": "D:20261220000000Z",
        }
    )
    data = doc.write(catalog, info)
    report = [
        "%s: %d of %d glyphs, %d bytes" % (face.name, face.kept, face.count, face.size)
        for face in (FONTS[name] for name in ("B", "P", "S"))
    ]
    return data, report


def main():
    data, report = build()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(data)
    print("%s: %d bytes, 5 pages" % (OUT.relative_to(ROOT), len(data)))
    for line in report:
        print("  " + line)


if __name__ == "__main__":
    sys.exit(main())
