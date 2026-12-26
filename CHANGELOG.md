# Changelog

Notable changes to Crawlroad, newest first. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Rule codes, CSV columns, the structure of `crawl.json` and the exit codes are
a public interface: any change to them is listed here.

## [Unreleased]

### Added

- Executables for Windows, macOS and Linux, built by the CI for each tagged
  version, with their SHA-256 sums.
- `crawlroad explain <RULE>`: what a rule means, why it matters and how to
  fix it. Without a rule, it lists them all.
- `--output` also writes `report.html`: the whole crawl as a page to read and
  to hand over. It is one file that opens offline and loads nothing. It has a
  map of the site by clicks from the start page, what to fix and how, a table
  of all the URLs with a sheet for each one, and how the crawl was done.
- `crawl.json`: the start time (`crawl.started`), the settings
  (`crawl.settings`) and a command that repeats the crawl (`crawl.command`).
  They have no passwords and no paths of the computer.
- `crawl.json`: `data` in each issue, with the facts behind `detail` (status,
  lengths, URLs…) as separate fields. The `detail` sentence is the same as
  before.
- `--lang es`: the summary, the report and `crawlroad explain` in Spanish.
  English is still the default. `crawl.json` and the CSV files are the same in
  both languages, `crawl.command` included; `--help` and the error messages stay
  in English.

### Changed

- The project is now called Crawlroad: until now it was seo-crawler. The
  command, the crate, the User-Agent, the name it obeys in robots.txt and
  `tool` in `crawl.json` are `crawlroad`.
- `http-page` leaves out the sites on this same computer: `localhost`,
  `*.localhost`, `127.0.0.0/8` and `::1`.
- The program carries the Barlow typefaces for the report, under the SIL Open
  Font License 1.1. The code is still MIT.

### Fixed

- `redirect-loop` also finds the loops that no other redirect leads into, such
  as two URLs that redirect to each other or one that redirects to itself.
- When the start URL has a user name and a password
  (`https://user:password@example.com`), they no longer appear on screen nor in
  any file. They are sent only to that site.
- In the report, the steps of a redirect are no longer pushed to the right in
  the sheet of a URL.
- In the report, the sheet of a URL that is only reached through a redirect says
  so and lists the URLs that redirect to it, instead of "0 pages".

## [0.1.0] - 2026-12-23

First version.

### Added

- Crawl of a whole site from its start URL: internal links, redirects recorded
  hop by hop, sitemaps (indexes and gzipped files included) and click depth.
- robots.txt is obeyed by default, `Crawl-delay` included.
- 38 checks in three levels: errors, warnings and notices.
- Summary on screen and, with `--output`, `pages.csv`, `links.csv`,
  `issues.csv` and `crawl.json`.
- `--check-external` to test the links to other sites.
- `--fail-on` to make a CI job fail when there are issues.

[Unreleased]: https://github.com/IvanChesa/crawlroad/commits/main
[0.1.0]: https://github.com/IvanChesa/crawlroad/commits/74205b0
