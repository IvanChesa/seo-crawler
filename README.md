# seo-crawler

An SEO crawler for the command line, written in Rust.

Point it at a website and it walks every internal link, the way a search
engine would, and tells you what is broken: dead links, redirect chains,
missing or duplicated titles, pages that are in the sitemap but should not
be, pages that should be and are not.

[Léelo en español](README.es.md).

```
$ seo-crawler https://example.com

seo-crawler 0.1.0  https://example.com/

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
[Releases page](https://github.com/IvanChesa/seo-crawler/releases). They need
nothing else installed. If that page is still empty, no version has been
published yet: use [`cargo install`](#with-cargo).

| System | File |
|--------|------|
| Windows (x64) | `seo-crawler-windows-x64.zip` |
| macOS, Apple silicon (M1 or later) | `seo-crawler-macos-arm64.tar.gz` |
| macOS, Intel | `seo-crawler-macos-x64.tar.gz` |
| Linux (x64) | `seo-crawler-linux-x64.tar.gz` |
| Linux (arm64) | `seo-crawler-linux-arm64.tar.gz` |

**Windows.** Download the zip and choose "Extract all". Open a terminal in the
extracted folder (right-click, "Open in Terminal") and run:

```powershell
.\seo-crawler.exe https://example.com
```

The program is not signed, so Windows may show a warning the first time. To
use it from any folder, add its folder to your `PATH`.

**macOS and Linux.** In a terminal, with the file for your system:

```sh
curl -LO https://github.com/IvanChesa/seo-crawler/releases/latest/download/seo-crawler-macos-arm64.tar.gz
tar -xzf seo-crawler-macos-arm64.tar.gz
./seo-crawler-macos-arm64/seo-crawler https://example.com
```

To use it from any folder, move `seo-crawler` to one in your `PATH`, such as
`/usr/local/bin`. The program is not signed by Apple: if you download it with
a browser instead of `curl`, macOS blocks it until you run
`xattr -d com.apple.quarantine` on the extracted `seo-crawler`.

On Linux the program uses the system's root certificates. A desktop or a server
has them; a minimal container may need the `ca-certificates` package.

**Check the download** (optional). Each release has a `SHA256SUMS` file. Your
file's sum must be the one listed there:

```sh
Get-FileHash seo-crawler-windows-x64.zip            # Windows (PowerShell)
shasum -a 256 seo-crawler-macos-arm64.tar.gz        # macOS
sha256sum seo-crawler-linux-x64.tar.gz              # Linux
```

### With cargo

You need [Rust](https://rustup.rs) 1.88 or newer and, on macOS and Linux, a C
compiler. This installs the current code of this repository:

```sh
cargo install --locked --git https://github.com/IvanChesa/seo-crawler
```

Once the [`seo-crawler` crate](https://crates.io/crates/seo-crawler) is on
crates.io, this installs the latest published version:

```sh
cargo install --locked seo-crawler
```

Or from a clone of this repository:

```sh
cargo install --locked --path .
```

## Use

```sh
# Crawl a site and print the summary
seo-crawler https://example.com

# Save everything as CSV and JSON
seo-crawler https://example.com --output report

# Also test the external links
seo-crawler https://example.com --check-external

# Go easy on a slow server: 2 requests at a time, 500 ms apart
seo-crawler https://example.com --concurrency 2 --delay 500

# Only the blog
seo-crawler https://example.com/blog/ --include '/blog/'

# In CI: fail the job when there are errors
seo-crawler https://staging.example.com --fail-on error

# What does this rule mean, and how do I fix it?
seo-crawler explain broken-page
```

Run `seo-crawler --help` for every option.

### What you get with `--output`

| File         | One row per | Contents |
|--------------|-------------|----------|
| `pages.csv`  | URL         | status, redirect target, click depth, response time, indexability and why, title, description, h1, canonical, robots directives, word count, links in and out… |
| `links.csv`  | link        | source, target, anchor text, nofollow, status of the target |
| `issues.csv` | issue       | severity, rule, URL, detail |
| `crawl.json` | (crawl)     | all of the above in one file |

### What a rule means

Every issue carries the code of its rule, such as `redirect-chain`.
`seo-crawler explain <RULE>` says what the rule means, why it matters and how
to fix it, without crawling anything:

```
$ seo-crawler explain redirect-chain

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

`seo-crawler explain`, without a rule, lists them all. With a code that does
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
| `http-page` | Page served over plain HTTP |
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
  token `seo-crawler`. A disallowed URL is recorded and never requested.
  `--ignore-robots` turns this off; use it on your own sites.
- **It identifies itself** as `seo-crawler/<version>` with a link to this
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
- An HTML report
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
explanation in `src/explanations/`.

## License

[MIT](LICENSE)
