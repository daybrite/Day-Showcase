<!--
Copyright © The Daybrite Project
SPDX-License-Identifier: MPL-2.0
-->

# The PDF page's document

`tour.pdf` is the document the PDF page opens: "Inside a PDF", five pages, each about one kind
of thing a PDF holds. `scripts/sample-pdf.py` writes it with the Python standard library alone,
from files this repository already carries. Rebuild it from the repository root:

```sh
python3 scripts/sample-pdf.py
```

The content is the same on every run. Streams are compressed with zlib, so a run with another
zlib version can write different bytes for the same pages.

## What the file contains

| Page | Content |
|---|---|
| 1 | A cover: a gradient, the logo with its transparency, and links to the other pages |
| 2 | Three embedded font subsets, a standard font with accented letters, and text that is outlined, spaced, scaled, turned, and used to clip a gradient |
| 3 | Two photographs stored as JPEG, one clipped to shapes and drawn twice; a picture with a soft mask; an indexed-color picture; a one-bit stencil; a gray ramp |
| 4 | Strokes, dashes, line ends and corners, Bézier curves with an even-odd fill, gradients along a line and around a point, transparency, tiling patterns, and a blend mode |
| 5 | A page in landscape: a chart drawn from paths, a highlight and a note with their appearance streams, and links |

The file also has an outline (a table of contents) and document information. Every stream uses
Flate compression except the photographs.

## Fonts

The three embedded fonts are subsets of the files in `resource/fonts/`: only the glyphs the
document's text uses, about 25 to 30 of each. They are embedded as TrueType outlines in
composite fonts, each with a map from its glyphs to Unicode, so the text can be selected and
searched.

| Font | Author | License |
|---|---|---|
| Bungee | David Jonathan Ross (The Bungee Project Authors) | [SIL Open Font License 1.1](https://openfontlicense.org) |
| Pacifico | Vernon Adams and others (The Pacifico Project Authors) | [SIL Open Font License 1.1](https://openfontlicense.org) |
| Special Elite | Astigmatic | [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) |

Body text is set in Helvetica, which the file names and does not embed. A PDF reader supplies
that font itself.

## Pictures

The two photographs are the copies in `resource/assets/nasa/pictures/`, embedded byte for
byte. They come from the [NASA Image and Video Library](https://images.nasa.gov);
`resource/assets/nasa/README.md` records NASA's terms for them.

| Picture | File | Credit |
|---|---|---|
| Blue Marble 2012 | `GSFC_20171208_Archive_e001386.jpg` | NASA (GSFC) |
| The Carina Nebula, seen by Webb's NIRCam | `carina_nebula.jpg` | NASA, ESA, CSA, STScI |

The logo is `resource/images/day_logo.png` at half its size. The pixel sunrise and the star
stencil are drawn in the script. The planet diameters in the chart are from NASA's planetary
fact sheets.
