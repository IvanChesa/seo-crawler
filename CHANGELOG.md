# Changelog

Notable changes to seo-crawler, newest first. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Rule codes, CSV columns, the structure of `crawl.json` and the exit codes are
a public interface: any change to them is listed here.

## [Unreleased]

### Added

- Executables for Windows, macOS and Linux, built by the CI for each tagged
  version, with their SHA-256 sums.
- `seo-crawler explain <RULE>`: what a rule means, why it matters and how to
  fix it. Without a rule, it lists them all.

### Fixed

- `redirect-loop` also finds the loops that no other redirect leads into, such
  as two URLs that redirect to each other or one that redirects to itself.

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

[Unreleased]: https://github.com/IvanChesa/seo-crawler/commits/main
[0.1.0]: https://github.com/IvanChesa/seo-crawler/commits/74205b0
