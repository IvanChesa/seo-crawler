# The HTML report: design mockup

Block 1.1 of [the plan](../../docs/PLAN.md). `mockup.html` is the design of
the report that `seo-crawler --output` will write from 0.2 on, accepted on
23 December 2026. Block 1.3 programmed it: the report itself is in
`src/report/`, which is what to change from now on. The mockup stays as the
reference of the design (see [What the program does otherwise](#what-the-program-does-otherwise)).

Open `mockup.html` in a browser. It is a single file, it loads nothing from
the network and it works from `file://`.

![The top of the report in the light scheme: the site that was crawled, a one-sentence verdict, the tally of findings and the first rows of the depth map](screenshots/desktop-light.png)

| What to fix, with one check open | The depth map marked by what needs fixing, dark scheme |
|---|---|
| ![The section "What to fix": errors first, one check open with what it means, why it matters, how to fix it and the four URLs it was found on](screenshots/desktop-light-fix.png) | ![The depth map in the dark scheme: one boxed row per number of clicks, one mark per URL, triangles for warnings and crosses for errors](screenshots/desktop-dark.png) |

<p>
  <img src="screenshots/phone-light.png" width="280" alt="The top of the report on a phone, light scheme">
  <img src="screenshots/phone-dark-sheet.png" width="280" alt="The sheet of one URL on a phone, dark scheme: its status, the three findings on it and how to fix each one">
</p>

## What is in this folder

| Path | What it is |
|---|---|
| `mockup.html` | The mockup. The report and the aids for reviewing it are kept apart inside it (see [For block 1.3](#for-block-13)). |
| `data/ivanchesa.com/` | `crawl.json` from a real crawl of https://ivanchesa.com, and a `meta.json` with what `crawl.json` does not record. |
| `data/test-site/` | The same for a real crawl of the local test site. |
| `tools/test-site.mjs` | The test site: a fictional bike shop served on localhost, with SEO problems planted on purpose. It listens on this computer only. |
| `tools/build-data.mjs` | Turns the two `crawl.json` files into the compact data embedded in `mockup.html`. |
| `fonts/` | The three typefaces embedded in `mockup.html`, and their licence (`OFL.txt`). |
| `tools/embed-fonts.mjs` | Writes them into `mockup.html` (see [Typography](#typography)). |
| `screenshots/` | The images on this page. |

The tools are plain Node scripts with no dependencies (run here with
Node 24).

## Looking at it

The striped bar at the top is not part of the report. It switches the data
and the colour scheme. The address can ask for the same, and for a few
states more:

| Parameter | Values | Effect |
|---|---|---|
| `data` | `test-site` (default), `ivanchesa`, `synthetic-10k` | Which set of data is drawn |
| `theme` | `light`, `dark` | Forces a colour scheme. Without it the report follows the system |
| `lens` | `issues`, `response` | Marks the map by what needs fixing, or by what the server answered |
| `hl` | a rule code, such as `missing-description` | Shows that check on the map |
| `open` | rule codes separated by commas | Opens those checks in "What to fix" |
| `sheet` | a path, such as `/sale/` | Opens the sheet of that URL |
| `at` | an element id, such as `urls` | Scrolls there |

Every parameter works in the query string and in the hash, written the same
way: `mockup.html?data=ivanchesa&open=canonicalised&at=fix` and
`mockup.html#data=ivanchesa&open=canonicalised&at=fix` give the same page.
The hash is read again whenever it changes, and the name of a set alone is
enough to choose the data: `mockup.html#synthetic-10k`. The switch in the
bar writes the set it shows into the hash, so a copied address opens the
same data.

Not every viewer passes the address on to the page:

| Where it is opened | What reaches the page |
|---|---|
| A browser, from `file://` or from a server | The query string and the hash: every parameter |
| An artifact on claude.ai | Only a plain name in the hash: the data set (`#ivanchesa`, `#test-site`, `#synthetic-10k`) |
| The preview panel of the Claude desktop app | Nothing. It opens a local file under an address of its own, without the query string or the hash |

Where nothing reaches the page, the bar chooses the data and the colour
scheme, and every other state is one press away in the report itself.

## The three sets of data

| Key | What it is | URLs | Findings |
|---|---|---|---|
| `test-site` | A real crawl of the test site in `tools/test-site.mjs`, run with `--check-external` | 179: 175 on the site and 4 links to another host | 11 errors, 160 warnings, 70 notices. 35 of the 38 checks find something |
| `ivanchesa` | A real crawl of https://ivanchesa.com on 23 December 2026 | 40 | No errors, no warnings, 6 notices (all `canonicalised`) |
| `synthetic-10k` | **Not a crawl.** 10,000 URLs made up in the browser by a seeded generator, to see how the layout and the scripts hold a large site | 10,000 | 258 errors, 2,789 warnings, 5,261 notices. 30 checks find something |

The synthetic set says what it is wherever it is shown: in the switch, in a
notice under the masthead and in "About this crawl". Its site
(`shop.example`), its date and its command are made up.

Three checks cannot fire on the test site: `mixed-content` needs HTTPS,
which a site on localhost does not have, and `no-sitemap` and
`no-robots-txt` are ruled out by the sitemap and the robots.txt that the
other checks need. `node design/report/tools/test-site.mjs --list` prints
what is planted, by rule code.

### Producing the data again

```sh
# The real site
cargo run --release -- https://ivanchesa.com --output target/report-ivanchesa
cp target/report-ivanchesa/crawl.json design/report/data/ivanchesa.com/

# The test site: start it in one terminal and crawl it from another
node design/report/tools/test-site.mjs
cargo run --release -- http://localhost:4173/ --check-external --output target/report-test-site
cp target/report-test-site/crawl.json design/report/data/test-site/

# Write both into mockup.html
node design/report/tools/build-data.mjs
```

`meta.json` is written by hand: the start time, the command and the
settings of the crawl. `crawl.json` does not record them and the report
needs them (see [What crawl.json does not carry](#what-crawljson-does-not-carry)).

## The design

### The idea: a roadbook

A crawl is a journey. It starts on one page and follows links outwards, and
the first thing worth knowing about each URL it meets is how far from the
start it was found. Rally crews carry journeys like that on paper, in a
roadbook: one boxed row for each stretch of road, with the distance on the
left, a drawing of the junction in the middle and the notes on the right.

The report is the crawler's roadbook. Its centrepiece, the depth map, is
that table: one boxed row for each number of clicks from the start page,
one mark for each URL found there, and a note of what was found. Two more
rows hold what has no distance: URLs that only the sitemap knows about, and
links to other sites. A dashed line marks 4 clicks, the depth beyond which
search engines visit less often.

The rest follows from there:

- **Colour is data; everything else is ink on paper.** Blue, amber and red
  appear only on the marks that say what state a URL is in. Text, rules,
  buttons and the masthead are ink, paper and greys, so a red cross is
  never competing with a red button.
- **Road signs, not coloured dots.** Every state has its own shape, so
  nothing is told by colour alone: on paper, in forced colours or for a
  colour-blind reader the map says the same.
- **One ink band.** The masthead is black in both colour schemes and holds
  what a client reads first: the site, a verdict in one sentence, the
  tally.
- **Boxes carry meaning.** The only boxed thing on the page is the
  roadbook. The other sections are lists and a table separated by rules,
  not cards.
- **No score.** The report does not grade the site out of 100. It says how
  many URLs have errors, and "About this crawl" says why there is no score.

### The report, section by section

1. **Masthead.** The site in the largest type on the page; a verdict that
   depends on what was found ("10 of 175 URLs have errors to fix first.",
   "No errors and no warnings on 40 URLs."); a paragraph that says in plain
   words what the crawler did; and the tally of errors, warnings, notices
   and checks that found nothing, each one a link to its place below. A
   severity with nothing found keeps its sign, unlit.
2. **Depth map.** The roadbook. "Mark each URL by" switches between two
   readings of the same map: what the server answered (the default) and
   what needs fixing. The legend counts each state and each entry is a
   button that leaves only that state lit. Pointing at a mark names the
   URL; pressing it opens its sheet.
3. **What to fix.** Errors, then warnings, then notices. Each check is a
   row that opens: what it means, why it matters and how to fix it, then
   the URLs it was found on with the detail the crawler recorded (10 at
   first, then 100 more at a time). Three actions: show the check on the
   map, list its URLs in the table, copy its URLs. The checks that found
   nothing are listed at the end, folded.
4. **All URLs.** A table with search, a filter by server answer, a filter
   by findings (any, a severity, none, or one check) and a filter by kind
   of URL. Eight sortable columns, 50 rows per page. A row opens the sheet.
   When the table has little room it keeps three columns: the URL with its
   title underneath, the answer and the findings.
5. **About this crawl.** When, from where, with which settings, what
   robots.txt and the sitemaps answered, how to read the report and the
   command to run it again.
6. **The sheet of one URL.** A panel at the side (the whole screen on a
   phone) with everything known about a URL: its findings with how to fix
   each, the server's answer, indexing, content, a shortest way from the
   start page and the pages that link to it. Previous and Next step through
   the list the sheet was opened from: the table as filtered, the URLs of
   one check, or one row of the map.

### Marks

| Mark | Colour | Marking by the server's answer | Marking by what needs fixing |
|---|---|---|---|
| Solid square | blue | OK: a page that answered 200 | A page with nothing found |
| Small square | blue | OK: an image or another file | The same |
| Hollow square | blue | | Notices only |
| Triangle pointing right | amber with a dark amber outline | Redirect | |
| Triangle pointing up | amber with a dark amber outline | | Warnings |
| Cross | red | Broken: 4xx, 5xx or no answer | Errors |
| Ring with a bar | grey | Not fetched: blocked by robots.txt, or never requested | |

The same seven marks are used in the map, its legend, the tally, the
headings of "What to fix", the table and the sheet. A cell of the map is
28 px on a desktop, 20 px on a phone and shrinks to 6 px for 10,000 URLs.

Pages that are fine are solid blue, not greyed out. The map shows the size
and the shape of the site first, and grey already means "not fetched".
Problems stand out by shape and hue, and one press on the legend leaves
only one state lit.

### Colour

| Token | Light | Dark | Used for |
|---|---|---|---|
| `--paper` | `#f2f4f3` | `#14191b` | Page background |
| `--field` | `#ffffff` | `#1d2427` | The sheet, inputs, the note of a mark |
| `--wash` | `#e6eae8` | `#1d2427` | Table row under the pointer, notices, the command |
| `--ink` | `#161b1e` | `#e9eeec` | Text, buttons, the focus ring |
| `--ink-2` | `#485154` | `#aab4b2` | Secondary text |
| `--mute` | `#667073` | `#8d999b` | The "not fetched" mark, placeholder and disabled text |
| `--line` | `#161b1e` | `#6b777a` | Heavy rules and the boxes of the roadbook |
| `--hair` | `#cdd4d2` | `#2f393d` | Hairlines between rows (decorative) |
| `--blue` | `#257de0` | `#338ced` | OK, nothing found, notices |
| `--amber` | `#f2a600` | `#d28e05` | Redirects, warnings |
| `--amber-edge` | `#7d5200` | `#d28e05` | The outline of the amber marks |
| `--red` | `#dc3c3d` | `#dc3c3d` | Broken, errors |
| masthead | `#101416` | `#101416` | The ink band. Its marks use the dark values in both schemes |

The light blue, amber and red are the ones the plan had already validated.
The dark values are new: a lighter blue and a deeper amber chosen with the
validator, and the same red. The schemes are written with `light-dark()`
and follow the system; `data-theme="light"` or `"dark"` on the root element
forces one.

### Typography

One family, embedded in the file: [Barlow](https://tribby.com/fonts/barlow/),
by Jeremy Tribby. Its author relates it to the highway signs, number plates,
buses and trains of California: the lettering of the road that the idea asks
for. It has a condensed width for the headings and a normal one for reading,
and its licence, the SIL Open Font License 1.1, lets it travel inside a
report.

| Role | Face | Behind it |
|---|---|---|
| Display: the site, headings, the numerals of the roadbook and the tally | Barlow Condensed Bold | `Bahnschrift, "DIN Alternate", "Avenir Next Condensed", "Roboto Condensed", "Arial Narrow", sans-serif`, weight 700, `font-stretch: 75%` |
| Text | Barlow Medium and SemiBold, with tabular figures | `Bahnschrift, "Avenir Next", "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif`, weights 400 and 600, `font-stretch: 92%` |
| Rule codes and commands only | The system's | `"Cascadia Mono", Consolas, "SF Mono", Menlo, ui-monospace, monospace` |

The design was accepted in Bahnschrift, the DIN typeface of Windows, and the
cuts were chosen to match it. The lower case is as tall (0.516 em in both).
Barlow's own Regular would be thinner, 0.071 em of stroke against 0.096, so
the text uses the Medium (0.096) and the SemiBold (0.116, against 0.112).
The three faces also borrow the ascent and descent of Bahnschrift, so every
line sits where it did.

| File in `fonts/` | Size |
|---|---|
| `BarlowCondensed-Bold.latin.woff2` | 22.4 KB |
| `Barlow-Medium.latin.woff2` | 22.0 KB |
| `Barlow-SemiBold.latin.woff2` | 22.8 KB |
| The three | 67.2 KB, which are 90.7 KB of the report once written as base64 |

They are the Latin cuts that Google Fonts serves, unchanged. Each has 227
characters: the Latin alphabet with the accents and signs of Spanish and of
its neighbours (`á ñ ü ¿ ¡ ª º « » · ç à ê ö ß`), curly quotes, dashes, the
ellipsis and the euro. A character they do not have, such as a Greek or a
Polish letter in the title of a crawled page, is drawn by the next face in
the list.

The files come from Google Fonts and not from the author's repository
because of the figures. In the repository (version 1.422) the tabular figures
of the condensed bold go from 0.412 to 0.481 em, so columns of numbers would
not line up. In these (version 1.408) all ten are equally wide.

To write them into the mockup again:

```sh
# From the files in fonts/
node design/report/tools/embed-fonts.mjs

# The same, after downloading any of them that is missing
node design/report/tools/embed-fonts.mjs --fetch
```

Nothing has to be installed: the cuts come ready made, and the script holds
the address and the SHA-256 of each one. The licence is in `fonts/OFL.txt`,
and its notice goes in every report, in the comment above the faces.

Sizes: 16 px text on a 1.5 line; 14 px for secondary lines and 13 px for
the unit under a numeral and for rule codes; headings at 21, 26 and 30 to
44 px; the site name from 42 to 90 px with the width of the window.
Running text is set to 70 characters a line at most. Labels are in
sentence case; nothing is set in capitals.

### Motion

One orchestrated moment: when the report opens, the rows of the map fill in
from the start page downwards, each from the left, the way the crawl went.
Two small movements answer an action: the sheet slides in and the arrow of
a check turns. All three exist only under
`prefers-reduced-motion: no-preference`; otherwise everything appears at
once.

### Wording

The report talks about URLs, clicks, answers and findings, not about
nodes, edges or issues objects. The verdict is a sentence, not a grade. A
button says what it does and the message that follows uses the same word
("Copy the 4 URLs", then "Copied 4 URLs"). An empty table says why it is
empty and offers the way out ("No URL matches these filters." and "Clear
the filters").

The explanations of the 38 checks in the mockup are drafts written for this
design. The final texts are those of block 1.2, in `src/explanations/`.

### Paper

Printing gives the light scheme whatever the screen showed, without the
black band, the controls or the review bar. Every check prints open with
its explanation and its first URLs; the table prints the rows that were on
screen with three columns, and a line on paper says that `pages.csv` and
`issues.csv` hold everything. Rows of the map, checks and table rows do not
split across pages.

## Checks

### Colours: the dataviz validator

`validate_palette.js` from the dataviz skill, with `--pairs all`, on every
surface a mark can sit on.

| Scheme | Colours | Surfaces | Result |
|---|---|---|---|
| Light | `#257de0`, `#f2a600`, `#dc3c3d` | `#f2f4f3`, `#ffffff`, `#e6eae8` | Lightness band, chroma floor, colour-blind separation (worst pair red and amber, ΔE 19.0 deutan, 20.0 tritan) and normal-vision floor (ΔE 24.1) pass. One warning: amber against the surface is 1.86:1, 2.05:1 and 1.69:1, below 3:1 |
| Dark | `#338ced`, `#d28e05`, `#dc3c3d` | `#14191b`, `#1d2427`, `#101416` | All checks pass on the three surfaces (worst pair red and amber, ΔE 10.7 deutan, 14.8 tritan; 18.2 normal vision) |

The warning is the one the plan expected ("amber must carry a shape or a
label as well as its colour") and it is answered three ways: every amber
mark has a dark amber outline (`#7d5200`, 6.17:1 on paper), its own shape,
and a word or a number next to it wherever it is not inside the map.

An earlier candidate for the dark red (`#eb6263`) was rejected by the
validator; the light red passes in dark mode and was kept.

### Accessibility review

**Standard:** WCAG 2.1 AA, plus the 44 px touch target (2.5.5, level AAA)
that the review skill asks for | **Date:** 23 December 2026 |
**Reviewed:** `mockup.html` with the three sets of data, light and dark,
at 1440, 390 and 320 px, in headless Chrome driven through the DevTools
protocol

**Issues found:** 9 | **Critical:** 0 | **Major:** 2, fixed |
**Minor:** 7, of which 5 fixed and 2 left open on purpose

#### Findings

| # | Issue | WCAG | Severity | State |
|---|---|---|---|---|
| 1 | The keyboard cursor of the map was drawn at the corner of the row, not on the URL it pointed at | 2.4.7 Focus Visible | Major | Fixed. The outline now sits on the mark for every key, in both schemes and at 390 px |
| 2 | On a touch screen several controls were under 44 px: legend buttons and inputs 36 px, URL links 35 px, links of the section bar 42 px | 2.5.5 Target Size | Major | Fixed. Under `(pointer: coarse)` all 151 controls of the test-site report measure at least 44 px at 390 px wide. The marks of the map are the exception (see 9) |
| 3 | URL buttons and the title of the sheet were named with stray spaces ("/ bikes/ road/"), from the points where a long URL may wrap | 4.1.2 Name, Role, Value; 2.5.3 Label in Name | Minor | Fixed. They carry the exact URL as their name |
| 4 | Titles, descriptions, headings and link texts quoted from the crawled site were not marked with their language (ivanchesa.com is in Spanish, the report in English) | 3.1.2 Language of Parts | Minor | Fixed. Quoted text carries the `lang` that its page declares |
| 5 | The note that names a mark could only be put away by moving the pointer or the focus | 1.4.13 Content on Hover or Focus | Minor | Fixed. Escape hides it until another mark is pointed at |
| 6 | When copying is refused by the browser, only the button said so | 4.1.3 Status Messages | Minor | Fixed. The message is also announced |
| 7 | With the root font size forced to 200 % by a user style, the eight columns of the table ran into each other. (Text at 200 % through the browser setting, and page zoom, already worked) | 1.4.4 Resize Text | Minor | Fixed. The table drops columns by its own width, with a container query |
| 8 | The note of a mark follows the pointer from mark to mark, so the pointer cannot be moved onto the note itself | 1.4.13 Content on Hover or Focus (hoverable) | Minor | Open, on purpose. Sweeping the pointer across the marks is the way the map is read, and a note that held the pointer would hide the marks under it. The same content stays put with the keyboard (it remains until Escape or the next key) and in the sheet that a press opens |
| 9 | A mark of the map is 28 px on a desktop, 20 px on a phone and 6 px with 10,000 URLs | 2.5.5 Target Size (and 2.5.8 of WCAG 2.2) | Minor | Open, on purpose. Every URL has a full-size control in the table, which is the equivalent the criterion allows; the legend isolates a state, and inside the sheet Previous and Next step to the neighbouring marks |

Nothing was found against 1.1.1, 1.3.1, 1.4.1, 1.4.3, 1.4.10, 1.4.11,
1.4.12, 2.1.1, 2.1.2, 2.4.1, 2.4.2, 2.4.3, 2.4.6, 3.1.1, 3.2.1, 3.2.2,
3.3.2 or 4.1.1. What supports that is below.

#### Colour contrast

Measured on the rendered page, not only on the tokens: all 959 runs of text
of the test-site report with a check open and a highlight on, and the text
of the sheet, in both schemes. No run is below its requirement. The closest
is the disabled "Previous" button at 4.6:1, which is exempt.

| Element | Foreground | Background | Ratio | Required | Pass |
|---|---|---|---|---|---|
| Text, light | `#161b1e` | `#f2f4f3` | 15.72:1 | 4.5:1 | Yes |
| Secondary text, light | `#485154` | `#f2f4f3` / `#e6eae8` | 7.37:1 / 6.70:1 | 4.5:1 | Yes |
| Placeholder and disabled text, light | `#667073` | `#ffffff` / `#f2f4f3` | 5.08:1 / 4.60:1 | 4.5:1 | Yes |
| Text, dark | `#e9eeec` | `#14191b` / `#1d2427` | 15.12:1 / 13.42:1 | 4.5:1 | Yes |
| Secondary text, dark | `#aab4b2` | `#14191b` / `#1d2427` | 8.34:1 / 7.41:1 | 4.5:1 | Yes |
| Masthead text and secondary text | `#e9eeec`, `#aab4b2` | `#101416` | 15.79:1, 8.72:1 | 4.5:1 | Yes |
| Blue mark, light | `#257de0` | `#f2f4f3` / `#ffffff` / `#e6eae8` | 3.74:1 / 4.13:1 / 3.40:1 | 3:1 | Yes |
| Red mark, light | `#dc3c3d` | `#f2f4f3` / `#ffffff` / `#e6eae8` | 4.00:1 / 4.41:1 / 3.64:1 | 3:1 | Yes |
| Amber mark, light: fill | `#f2a600` | `#f2f4f3` | 1.86:1 | 3:1 | No: carried by the outline |
| Amber mark, light: outline | `#7d5200` | `#f2f4f3` / `#ffffff` / `#e6eae8` | 6.17:1 / 6.82:1 / 5.62:1 | 3:1 | Yes |
| Grey mark, light | `#667073` | `#f2f4f3` | 4.60:1 | 3:1 | Yes |
| Blue, red, amber and grey marks, dark | `#338ced`, `#dc3c3d`, `#d28e05`, `#8d999b` | `#14191b` | 5.16:1, 4.02:1, 6.43:1, 6.05:1 | 3:1 | Yes |
| The same on the sheet, dark | | `#1d2427` | 4.58:1, 3.57:1, 5.71:1, 5.37:1 | 3:1 | Yes |
| Blue, red and amber marks on the masthead | `#338ced`, `#dc3c3d`, `#d28e05` | `#101416` | 5.39:1, 4.20:1, 6.71:1 | 3:1 | Yes |
| Boxes of the roadbook and heavy rules | `#161b1e` light, `#6b777a` dark | paper | 15.72:1, 3.84:1 | 3:1 | Yes |
| Focus ring | `--ink` | paper | 15.72:1 light, 15.12:1 dark | 3:1 | Yes |
| Hairlines between rows | `#cdd4d2`, `#2f393d` | paper | 1.36:1, 1.50:1 | none: decorative | |

#### Keyboard

Driven with real key events. The order of focus follows the page from top
to bottom, and nothing is reachable only with a pointer.

| Element | Tab | Enter or Space | Escape | Arrow keys |
|---|---|---|---|---|
| "Skip to the report" | First stop | Jumps past the masthead | | |
| Tally in the masthead | Four links | Jumps to that severity; the last one opens the folded list of clean checks | | |
| Section bar | Four links | Jumps to the section, which stops below the bar | | |
| "Mark each URL by" | One stop | Space selects | | Left and Right change the reading |
| Legend | One stop for each state | Leaves that state lit, or all of them again (`aria-pressed`) | | |
| A row of the map | One stop for each row | Opens the sheet of the URL under the cursor | Puts the note away | Arrows move between URLs and on to the next row, Home and End go to the ends of the row, Ctrl+Home and Ctrl+End to the first and the last URL of the map, Page Up and Page Down to the row above or below |
| A check | One stop | Opens and closes it | | |
| Actions and URLs inside a check | In order | Show on the map, list in the table, copy, open the sheet | | |
| Column headings of the table | One stop each | Sorts, and again to reverse. `aria-sort` changes and the status line says "Sorted by time, slowest first" | | |
| Search and filters | In order | Native controls | | Native |
| A row of the table | Its URL | Opens the sheet | | |
| The sheet | Focus moves to Close and stays inside | Previous and Next step through the list; at either end the focus moves to the other button | Closes it and returns the focus to where it was opened from | |

Focus is always visible: a 2.5 px ink outline, or the square cursor on the
map. It is never left under the sticky section bar: `scroll-padding-top`
takes the measured height of the bar, checked over 116 stops forwards and
65 backwards.

#### Screen reader

Taken from the accessibility tree that Chrome exposes (3,060 nodes for the
test-site report, no control without a name, no duplicate id). No screen
reader was listened to.

| Element | Exposed as |
|---|---|
| Page | Title "localhost:4173: seo-crawler report", `lang="en"` |
| Structure | Banner, two navigations ("Sections of this report", "Pages of the URL table"), main, four regions named by their headings, content info |
| Headings | Level 1 "Crawl report for localhost:4173"; level 2 "Depth map", "What to fix", "All URLs", "About this crawl"; level 3 under them |
| Marks | Hidden. The words next to them carry the state: "404 Not Found", "1 error", "2 warnings" |
| "Mark each URL by" | A radio group with two radios |
| Legend | Buttons "OK 164", "Redirect 6"…, pressed or not |
| A row of the map | List box "1 click from the start page: 35 URLs", described by the keys it takes. The active option reads, for example, "/promo/, 302 Found, 1 error, 1 warning", with its position in the row |
| A check | Disclosure "Internal URL answers with a 4xx or 5xx error 4 URLs broken-page", expanded or collapsed |
| The table | Table "All URLs" with column headers; the sorted one has `aria-sort` |
| Changes | Status messages: "179 URLs. Showing 1 to 50. Sorted by issues, most serious first.", "2 of 4 with this finding", "Copied 4 URLs" |
| The sheet | Modal dialog named by the full URL |

The options of a list box are not one element for each URL: two elements
are reused and `aria-activedescendant`, `aria-posinset` and `aria-setsize`
say where the cursor is. It keeps 10,000 URLs out of the accessibility
tree, and it is the part that most needs listening to with a real screen
reader.

#### Other conditions

| Condition | How it was checked | Result |
|---|---|---|
| 320 px wide (1.4.10 Reflow) | The three sets of data | No horizontal scroll, nothing wider than the window. The section bar wraps to two lines and anchors still stop below it |
| Text at 200 % (1.4.4) | Browser default font size set to 32 px at 1280 px; page zoom 200 % | Nothing clipped or overlapping |
| Text spacing (1.4.12) | Line height 1.5, letter spacing 0.12 em, word spacing 0.16 em, paragraph spacing 2 em, at 1440, 390 and 320 px | Nothing clipped, page and sheet |
| Forced colours | Emulated `forced-colors: active` | Marks, legend, boxes, the selected reading, links and buttons all visible |
| Reduced motion | Emulated `prefers-reduced-motion: reduce` | No animation; the rows are there at once |
| Print | Print media and a PDF made from a dark session | 23 A4 pages for the test site, on white |
| Touch | Phone emulation with a coarse pointer | No control under 44 px, marks of the map aside |
| No network | Every request of the page recorded, with the network on and cut off | None but the file itself. The three typefaces load from inside it |

#### Not tested

- No screen reader: NVDA, JAWS, VoiceOver or TalkBack.
- No browser other than Chrome: Firefox and Safari were not opened.
- No real phone and no real printer: both are emulated.
- No real high-contrast theme of Windows: `forced-colors` is emulated.
- No browser that ignores `ascent-override` and `descent-override`, which
  place the embedded typefaces on the line. With the two removed, in Chrome,
  the text sits a tenth of an em lower; nothing is cut and nothing overlaps.
- No system other than Windows. The text is drawn from the same three files
  everywhere; the monospaced face is the system's, and so is the rest if
  those files fail to load. On Windows nothing is cut or overlaps without
  them.

### 10,000 URLs

With the synthetic set, on the machine this was made on (Chrome, 1440 px),
before the typefaces were embedded. The ranges are what two runs gave:

| What | Time |
|---|---|
| Open the report: generate the data, parse and draw | 0.2 to 0.35 s |
| Drawing alone | 190 ms |
| Change the reading of the map | 10 to 19 ms |
| Show a check on the map | 15 to 22 ms |
| Sort the table by title; by time | 30 to 44 ms; 15 ms |
| Search; filter by a check | 5 to 7 ms; 3 to 6 ms |
| Open a check found on 861 URLs; 100 more rows | 1 ms; 7 ms |
| Open the sheet of a URL | 17 to 24 ms |

With 10,000 URLs the page holds 2,743 elements, because none of them is
one per URL: the map is 40 SVG paths (one for each row and kind of mark),
the table draws 50 rows and a check draws its URLs as they are asked for.
The memory in use is 17 to 18 MB.

The typefaces do not make it slower to open. The mockup with and without
them, opened in turns ten times each on a busy computer, was ready in 226
and 276 ms with 10,000 URLs and in 66 and 55 ms with the test site
(medians): less than what one run differs from the next. The other actions
above, measured again under the same load, took from 1 to 68 ms.

The data of 10,000 URLs is 4.8 MB of JSON, about 480 bytes for each URL,
and parsing it takes 37 ms. The styles and scripts of the report add 92 KB
before any minifying, and the typefaces 90.7 KB. The real crawls embed 30 KB
(40 URLs) and 78 KB (179 URLs).

## For block 1.3

### What is report and what is mockup

Inside `mockup.html`:

| Part | Where | For 1.3 |
|---|---|---|
| The report | `<style id="report-css">`, the markup inside `<body>` except the review bar, `<script id="report-js">` | This is what the program writes |
| The typefaces | `<style id="report-fonts">`, written by `tools/embed-fonts.mjs` | Part of the report, as it is. The program will carry them, so `fonts/OFL.txt` has to go with its source and its packages |
| The mockup | `<style id="mockup-css">`, the review bar (`.review`), `<script id="mockup-js">` | Leave out. It holds the data switch, the address parameters and the generator of the synthetic set |
| The data | Two `<script type="application/json">` blocks, `#data-ivanchesa` and `#data-test-site` | One block, written by the program |

`#report-js` exposes one object, `SeoCrawlerReport`, and the mockup calls
`SeoCrawlerReport.render(data, { flag, about })`. In the real report the
script reads its one data block and calls `render` itself; `flag` and
`about` exist only for the synthetic notice.

### The data the report embeds

`tools/build-data.mjs` shows how it is derived from a crawl. The shape is a
proposal: it is what made 10,000 URLs fit in 4.8 MB. Keys whose value says
nothing (null, false, empty, zero where zero is the usual case) are left
out.

Top level: `v` (version of this shape, 0), `tool`, `version`, `seed`,
`started`, `command`, `settings`, `duration` (seconds), `truncated`,
`interrupted`, `robots`, `sitemaps`, `sitemap_urls` and `summary` as in
`crawl.json`, then:

- `rules`: `[code, severity, title]` for the 38 checks, in the order of
  `RULES` in `src/checks.rs`.
- `issues`: `[rule index, page index or -1, detail]`, with the URL as a
  fourth item when it is not one of the pages.
- `pages`: one object for each URL.

| Key | Meaning |
|---|---|
| `u` | The URL |
| `x` | True when it is on another site |
| `s`, `e`, `ct` | Status, the error when there was no answer, content type |
| `r` | Where it redirects: the index of that page, or the URL when it is not in the crawl |
| `d` | Clicks from the start page |
| `ms`, `b` | Response time and size in bytes |
| `rb`, `sm`, `xr` | Blocked by robots.txt, listed in the sitemap, the `X-Robots-Tag` header |
| `ix`, `why` | Indexable, and the reason when it is not (as `Page::indexability` in `src/model.rs`) |
| `n`, `in` | How many pages link to it, and the first 12 as `[page index, link text, is image, nofollow]` |
| `via` | A page one click closer to the start that links here: the report builds "a shortest way here" from it |
| `h` | Only for pages that were read: `t` title, `tn` title tags when not one, `ds` description, `dn`, `mr` meta robots, `c` canonical (1 when it is the URL itself), `cn`, `h1` (list), `h2` (count), `lang`, `vp` (0 when there is no viewport), `w` words, `img`, `alt` (images without alt), `ld` JSON-LD blocks, `og`, `mx` insecure resources, `li` and `le` links to this site and to others, `hl` hreflang entries |

The report computes the rest when it opens: the groups of the map, the
counts for each URL and the text that search runs on.

### What crawl.json does not carry

The report shows three things that `crawl.json` 0.1 does not record. The
mockup takes them from `meta.json`; the program knows them when it writes
the report.

- When the crawl started.
- The settings: concurrency, delay, limits, timeout, user agent, robots,
  sitemaps, external links, subdomains, include and exclude patterns.
- The command line, for "Run it again".

If crawls are to be compared later (phase 4), the same three belong in
`crawl.json` too. That changes a public format, so it is a decision for the
control session.

### What the program does otherwise

Where the mockup and the real data did not agree, or the report has to be
safe with the texts of any site:

- The words are apart from the drawing, one file per language
  (`src/report/assets/en.js`), and the texts of the rules come from
  `src/explanations/`.
- The page forbids any script but its own and any load (a Content Security
  Policy), and has a line of text for viewers that do not run scripts.
- The command is put together from the settings, so that it has no paths
  nor passwords. It says "The command that repeats this crawl".
- `detail` comes in pieces (`src/detail.rs`): the URLs are links without
  looking for them in a sentence.
- In the data (version 1): `rules` also has the three texts, `limits` has
  the thresholds, `timeout_s` is `timeout_secs`, and texts over 1,000
  characters come cut, with `tl`, `dl` and `hn` for the real figures.
- "How it was done" has one more row, "Access", when the start URL had a
  user name and a password. It does not say which.
- `http-page` does not fire on localhost, so the test site has 104 warnings
  fewer than in the mockup.

### Decisions taken

The design was accepted on 23 December 2026, with three points settled:

- **The second reading of the map** ("what needs fixing") stays. The plan
  described one map. The default is still "what the server answered", the
  view a client understands; the second is the view an SEO works from.
- **Healthy pages stay solid blue**, where the starting point in the plan
  had them recede (see [Marks](#marks)).
- **A typeface is embedded**, so that the report looks the same on every
  system, at the price of 90.7 KB in each one. It is Barlow (see
  [Typography](#typography)).

### Decisions left open

- **The note of a mark** cannot be reached with the pointer (finding 8). If
  strict conformance is wanted, it can be made to stay when the pointer
  reaches it, at the cost of the sweep.
- **Details as prose.** The `detail` of a finding is an English sentence
  with URLs inside ("404; linked from 2 pages, e.g. …", "2 hops: a -> b ->
  c"). The mockup finds the URLs in it and turns them into links. A
  structured detail would make that exact, and block 1.4 needs it to say
  the same in Spanish.
- **The table redraws** its 50 rows on every sort or filter. Fast enough at
  10,000 URLs; at 100,000 the filter itself would need care.

## Skills used

- **frontend-design**, for the direction: one idea taken from the subject,
  a token system written before the code, and one bold element kept apart
  from quiet surroundings.
- **dataviz**, for the map: the form, colour assigned by the job it does,
  the palette validator in both schemes, the hover layer and the legend.
- **design:accessibility-review**, for the review above, in its format.
- **Modern Web Guidance**, for the patterns: the sortable table, the modal
  dialog, the responsive table, dark mode with `light-dark()` and the
  disclosure rows.
