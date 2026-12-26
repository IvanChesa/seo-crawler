# Contributing

Bug reports, ideas and pull requests are welcome, in English or Spanish.

## Reporting a problem

Open an [issue](https://github.com/IvanChesa/crawlroad/issues/new/choose).
The most useful thing you can add is a URL, or a piece of HTML, that shows the
problem.

## Changing the code

For anything bigger than a small fix, open an issue first: the
[plan](docs/PLAN.md) (in Spanish) may already cover it, or rule it out.

1. Install [Rust](https://rustup.rs) 1.88 or newer.
2. Make the change, with a test. `tests/crawl.rs` crawls a small site served
   from your own machine; add a page there when a check needs one.
3. Run what the CI runs:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

4. Add a line under "Unreleased" in [CHANGELOG.md](CHANGELOG.md) if someone
   using the program would notice the change.
5. Open the pull request against `main`.

A few things to know before you start:

- **The code has three stages.** `crawler` records what is there, `checks`
  decides what is wrong, `report` prints and writes it. A new check is a row
  in `RULES`, its logic, its test and its explanation (what it means, why it
  matters, how to fix it) in `src/explanations/`, in English and in Spanish.
- **Some things are a public interface**: rule codes, CSV columns, the
  structure of `crawl.json` and the exit codes. Say so clearly if you need to
  change one.
- **No new dependencies that compile C**, and only licences compatible with
  MIT.
- **`README.md` and `README.es.md` change together**, and so do the texts of the
  report, `en.js` and `es.js` in `src/report/assets/`. If you do not write
  Spanish, say so in the pull request and it will be translated.
- **Do not test against other people's sites.** Use the local test site or
  your own.

Out of scope: getting around blocks (CAPTCHAs, browser fingerprints, IP
rotation) and code or text copied from other tools.

Contributions are published under the [MIT licence](LICENSE).
