# Crawlroad

Crawlroad is an SEO crawler for the command line, written in Rust.

Point it at a website and it walks every internal link, the way a search
engine would, and tells you what is broken: dead links, redirect chains,
missing or duplicated titles, pages that are in the sitemap but should not
be, pages that should be and are not.

[Léelo en español](README.es.md).

```
$ crawlroad https://example.com

Crawlroad 0.1.0  https://example.com/

  URLs crawled        312 in 9.4 s
  HTML pages          287 (251 indexable)
  Redirects (3xx)     14
  Client errors (4xx) 3
  Server errors (5xx) 0
  Failed requests     0
  Blocked by robots   2
  robots.txt          200
  Sitemap             1 file, 260 URLs

ERRORS
     3  Internal URL answers with a 4xx or 5xx error  broken-page
        https://example.com/old-offer  404; linked from 12 pages, e.g. https://example.com/
        …
WARNINGS
     4  Redirect chain (two or more hops)  redirect-chain
        http://example.com/blog  2 hops: http://example.com/blog -> https://example.com/blog -> https://example.com/blog/
        …

7 errors, 31 warnings, 58 notices
```

## Install

### Download it

Each published version comes with executables on the
[Releases page](https://github.com/IvanChesa/crawlroad/releases). They need
nothing else installed. If that page is still empty, no version has been
published yet: use [`cargo install`](#with-cargo).

| System | File |
|--------|------|
| Windows (x64) | `crawlroad-windows-x64.zip` |
| macOS, Apple silicon (M1 or later) | `crawlroad-macos-arm64.tar.gz` |
| macOS, Intel | `crawlroad-macos-x64.tar.gz` |
| Linux (x64) | `crawlroad-linux-x64.tar.gz` |
| Linux (arm64) | `crawlroad-linux-arm64.tar.gz` |

**Windows.** Download the zip and choose "Extract all". Open a terminal in the
extracted folder (right-click, "Open in Terminal") and run:

```powershell
.\crawlroad.exe https://example.com
```

The program is not signed, so Windows may show a warning the first time. To
use it from any folder, add its folder to your `PATH`.

**macOS and Linux.** In a terminal, with the file for your system:

```sh
curl -LO https://github.com/IvanChesa/crawlroad/releases/latest/download/crawlroad-macos-arm64.tar.gz
tar -xzf crawlroad-macos-arm64.tar.gz
./crawlroad-macos-arm64/crawlroad https://example.com
```

To use it from any folder, move `crawlroad` to one in your `PATH`, such as
`/usr/local/bin`. The program is not signed by Apple: if you download it with
a browser instead of `curl`, macOS blocks it until you run
`xattr -d com.apple.quarantine` on the extracted `crawlroad`.

On Linux the program uses the system's root certificates. A desktop or a server
has them; a minimal container may need the `ca-certificates` package.

**Check the download** (optional). Each release has a `SHA256SUMS` file. Your
file's sum must be the one listed there:

```sh
Get-FileHash crawlroad-windows-x64.zip            # Windows (PowerShell)
shasum -a 256 crawlroad-macos-arm64.tar.gz        # macOS
sha256sum crawlroad-linux-x64.tar.gz              # Linux
```

### With cargo

You need [Rust](https://rustup.rs) 1.88 or newer and, on macOS and Linux, a C
compiler. This installs the current code of this repository:

```sh
cargo install --locked --git https://github.com/IvanChesa/crawlroad
```

Once the [`crawlroad` crate](https://crates.io/crates/crawlroad) is on
crates.io, this installs the latest published version:

```sh
cargo install --locked crawlroad
```

Or from a clone of this repository:

```sh
cargo install --locked --path .
```

## Use

```sh
# Crawl a site and print the summary
crawlroad https://example.com

# Save everything: a report to read, and the data as CSV and JSON
crawlroad https://example.com --output report

# Also test the external links
crawlroad https://example.com --check-external

# Go easy on a slow server: 2 requests at a time, 500 ms apart
crawlroad https://example.com --concurrency 2 --delay 500

# Only the blog
crawlroad https://example.com/blog/ --include '/blog/'

# In CI: fail the job when there are errors
crawlroad https://staging.example.com --fail-on error

# What does this rule mean, and how do I fix it?
crawlroad explain broken-page

# The summary and the report in Spanish
crawlroad https://example.com --output report --lang es
```

Run `crawlroad --help` for every option.

`--lang es` puts in Spanish what is there to be read: the summary, the report
and `crawlroad explain`. The data (`crawl.json` and the CSV files), `--help` and
the error messages are always in English, so scripts work the same with any
language.

### What you get with `--output`

| File         | One row per | Contents |
|--------------|-------------|----------|
| `report.html`| (crawl)     | the report: a page to read and to hand over |
| `pages.csv`  | URL         | status, redirect target, click depth, response time, indexability and why, title, description, h1, canonical, robots directives, word count, links in and out… |
| `links.csv`  | link        | source, target, anchor text, nofollow, status of the target |
| `issues.csv` | issue       | severity, rule, URL, detail |
| `crawl.json` | (crawl)     | the data of the three CSV files in one, with the settings of the crawl |

### The report

`report.html` is one file. Open it in a browser, or send it to whoever has to
fix the site: it works offline, loads nothing from the network and prints well.

![The top of a report: the site that was crawled, a one-sentence verdict, how many errors, warnings and notices there are, and the first rows of the depth map](docs/report.png)

It has four parts:

- **Depth map**: one mark per URL, in rows by how many clicks it is from the
  start page. The marks show what each URL answered or what needs fixing on it.
- **What to fix**: the rules that found something, errors first. Each one says
  what it means, why it matters, how to fix it and on which URLs.
- **All URLs**: a table to search, filter and sort. Any URL, here or on the
  map, opens a sheet with everything known about it: its issues, its texts, the
  way to it from the start page and the pages that link to it.
- **About this crawl**: when and how it was done, what was left out, the limits
  behind the rules and a command that repeats it.

The report has the addresses and texts of the site, so treat it like the site
itself if that is private. It does not have the user name and password of a
start URL such as `https://user:password@example.com`, nor any path of your
computer. It is in English, or in Spanish with `--lang es`.

### What a rule means

Every issue carries the code of its rule, such as `redirect-chain`.
`crawlroad explain <RULE>` says what the rule means, why it matters and how
to fix it, without crawling anything:

```
$ crawlroad explain redirect-chain

Redirect chain (two or more hops)
warning  redirect-chain

What it means
  This URL redirects to another one that also redirects: it takes two or more
  redirects to get to the end. Each chain is reported once, on its first URL.

Why it matters
  Every redirect adds a wait before the page appears, and search engines may
  give up on very long chains.

How to fix it
  Redirect the first URL straight to the final one, and do the same with the
  ones in between. Then update the links that still use the old addresses.
```

`crawlroad explain`, without a rule, lists them all. With a code that does
not exist it suggests the closest ones and exits with status 2.

## What it checks

**Errors**: broken for users or search engines.

| Rule | Meaning |
|------|---------|
| `broken-page` | Internal URL answers with a 4xx or 5xx error |
| `fetch-error` | Internal URL could not be fetched (timeout, DNS, TLS…) |
| `redirect-loop` | Redirect that never ends |
| `missing-title` | Page without a `<title>` |
| `canonical-broken` | Canonical points to a URL that is not a 200 page |
| `noindex-in-sitemap` | Sitemap lists a noindex page |
| `sitemap-non-200` | Sitemap lists a URL that redirects or fails |
| `mixed-content` | HTTPS page loads resources over HTTP |

**Warnings**: probably hurting.

| Rule | Meaning |
|------|---------|
| `redirect-chain` | Redirect chain of two or more hops |
| `internal-redirect-link` | Internal links point to a URL that redirects |
| `broken-external-link` | External link target answers with an error (needs `--check-external`) |
| `duplicate-title`, `duplicate-description`, `duplicate-content` | Shared by several indexable pages |
| `multiple-titles`, `multiple-descriptions`, `multiple-canonicals` | The tag appears more than once |
| `missing-description`, `missing-h1` | The page has none |
| `orphan-page` | In the sitemap, but no page links to it |
| `http-page` | Page served over plain HTTP (sites on your own computer are left out) |
| `image-missing-alt` | Images without an `alt` attribute |
| `missing-lang`, `missing-viewport` | No `lang` on `<html>`; no viewport meta tag |

**Notices**: good to know, often intentional.

`title-too-long` (over 60 characters), `title-too-short` (under 20),
`description-too-long` (over 160), `description-too-short` (under 70),
`multiple-h1`, `missing-canonical`, `canonicalised`, `noindex`,
`blocked-by-robots`, `not-in-sitemap`, `slow-response` (over 2 s),
`deep-page` (more than 4 clicks from the start), `no-sitemap`,
`no-robots-txt`.

## How it behaves

- **It obeys robots.txt**, including `Crawl-delay`, under the user agent
  token `crawlroad`. A disallowed URL is recorded and never requested.
  `--ignore-robots` turns this off; use it on your own sites.
- **It identifies itself** as `crawlroad/<version>` with a link to this
  repository. Change it with `--user-agent`.
- **`example.com` and `www.example.com` are one site.** Other subdomains
  are external unless you pass `--include-subdomains`.
- **Redirects are never followed silently.** Each hop is its own row, so
  chains and loops show up as they are.
- **Sitemaps** are found through robots.txt, or at `/sitemap.xml`. Sitemap
  indexes and gzipped files are read. URLs listed there that no page links
  to are fetched at the end and reported as orphans.
- **Click depth** is the shortest path from the start URL; following a
  redirect costs no click.
- **It does not run JavaScript.** It sees the HTML the server sends, which
  is what you want to audit first. Content that only exists after scripts
  run is invisible to it.

## Not there yet

- JavaScript rendering
- hreflang validation (return links, language codes)
- Checking CSS, scripts and fonts for broken URLs
- Structured data validation
- Comparing two crawls

## Development

```sh
cargo test          # unit tests and an end-to-end crawl of a local test site
cargo clippy --all-targets -- -D warnings
cargo fmt
```

The code is three stages, one module each: `crawler` records what is
there, `checks` decides what is wrong, `report` prints and writes it.
A new check is a row in `RULES`, a few lines in `checks::analyze` and its
explanation in `src/explanations/`. The HTML report is in
`src/report/`: `html.rs` puts together the files in `assets/`.

## License

[MIT](LICENSE), except the typefaces inside the HTML report: Barlow and Barlow
Condensed, by Jeremy Tribby, under the
[SIL Open Font License 1.1](src/report/assets/fonts/OFL.txt). Your reports are
yours: neither licence puts conditions on what you do with them.
