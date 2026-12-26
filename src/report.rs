//! The summary printed on screen and the files written with `--output`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use anstyle::{AnsiColor, Style};
use anyhow::{Context, Result};
use serde::Serialize;

use crate::checks::{Issue, RULES, Rule, Severity};
use crate::explanations::{Lang, explanation_for, title_for};
use crate::model::CrawlResult;
use crate::{BRAND, NAME};

mod html;
mod screen;

use screen::Words;

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub urls: usize,
    pub internal_urls: usize,
    pub html_pages: usize,
    pub indexable_pages: usize,
    pub redirects: usize,
    pub client_errors: usize,
    pub server_errors: usize,
    pub failed_requests: usize,
    pub blocked_by_robots: usize,
    pub external_urls_checked: usize,
    pub errors: usize,
    pub warnings: usize,
    pub notices: usize,
}

impl Summary {
    pub fn new(crawl: &CrawlResult, issues: &[Issue]) -> Self {
        let mut s = Summary {
            urls: crawl.pages.len(),
            ..Summary::default()
        };
        for page in &crawl.pages {
            if !page.internal {
                s.external_urls_checked += 1;
                continue;
            }
            s.internal_urls += 1;
            if page.blocked_by_robots {
                s.blocked_by_robots += 1;
                continue;
            }
            match page.status {
                None => s.failed_requests += 1,
                Some(300..=399) => s.redirects += 1,
                Some(400..=499) => s.client_errors += 1,
                Some(500..=599) => s.server_errors += 1,
                Some(_) => {}
            }
            if page.status == Some(200) && page.html.is_some() {
                s.html_pages += 1;
                if page.indexability().0 {
                    s.indexable_pages += 1;
                }
            }
        }
        for issue in issues {
            match issue.severity {
                Severity::Error => s.errors += 1,
                Severity::Warning => s.warnings += 1,
                Severity::Notice => s.notices += 1,
            }
        }
        s
    }
}

const BOLD: Style = Style::new().bold();
const DIM: Style = Style::new().dimmed();

const SEVERITIES: [Severity; 3] = [Severity::Error, Severity::Warning, Severity::Notice];

fn severity_style(severity: Severity) -> Style {
    let color = match severity {
        Severity::Error => AnsiColor::Red,
        Severity::Warning => AnsiColor::Yellow,
        Severity::Notice => AnsiColor::Cyan,
    };
    Style::new().bold().fg_color(Some(color.into()))
}

/// Print the result of the crawl. Up to `examples` URLs are shown per rule.
pub fn print_summary(crawl: &CrawlResult, issues: &[Issue], examples: usize, lang: Lang) {
    let mut out = anstream::stdout().lock();
    // A closed pipe (`crawlroad … | head`) is not worth a panic.
    let _ = write_summary(&mut out, crawl, issues, examples, lang);
}

/// Print where the files are or, without a folder, how to get them.
pub fn print_output(dir: Option<&Path>, lang: Lang) {
    let _ = writeln!(anstream::stdout().lock(), "{}", screen::output(dir, lang));
}

pub use screen::progress;

fn write_summary(
    out: &mut impl Write,
    crawl: &CrawlResult,
    issues: &[Issue],
    examples: usize,
    lang: Lang,
) -> std::io::Result<()> {
    let s = Summary::new(crawl, issues);
    let words = Words::of(lang);
    let num = |n: usize| lang.number(n);
    let row =
        |out: &mut dyn Write, label: &str, value: String| writeln!(out, "  {label:<20}{value}");

    writeln!(out)?;
    writeln!(
        out,
        "{BOLD}{BRAND} {}{BOLD:#}  {}",
        env!("CARGO_PKG_VERSION"),
        crawl.seed
    )?;
    writeln!(out)?;
    let seconds = lang.decimal(format!("{:.1}", crawl.duration.as_secs_f64()));
    row(
        out,
        words.urls_crawled,
        format!("{} {} {seconds} s", num(s.internal_urls), words.in_time),
    )?;
    row(
        out,
        words.html_pages,
        format!(
            "{} ({})",
            num(s.html_pages),
            words.indexable.count(s.indexable_pages, lang)
        ),
    )?;
    row(out, words.redirects, num(s.redirects))?;
    row(out, words.client_errors, num(s.client_errors))?;
    row(out, words.server_errors, num(s.server_errors))?;
    row(out, words.failed_requests, num(s.failed_requests))?;
    row(out, words.blocked, num(s.blocked_by_robots))?;
    if s.external_urls_checked > 0 {
        row(out, words.external_urls, num(s.external_urls_checked))?;
    }
    if let Some(robots) = &crawl.robots {
        let mut text = match robots.status {
            Some(status) => status.to_string(),
            None => words.robots_failed.into(),
        };
        if let Some(delay) = robots.crawl_delay_secs {
            text.push_str(&screen::crawl_delay(&lang.decimal(delay.to_string()), lang));
        }
        row(out, "robots.txt", text)?;
    }
    if !crawl.sitemaps.is_empty() {
        let found = crawl
            .sitemaps
            .iter()
            .filter(|f| f.status == Some(200))
            .count();
        let text = if found == 0 {
            words.no_sitemap.to_string()
        } else {
            format!(
                "{}, {}",
                words.files.count(found, lang),
                words.urls.count(crawl.sitemap_urls, lang)
            )
        };
        row(out, "Sitemap", text)?;
    }

    if crawl.interrupted {
        writeln!(out, "\n  {}", words.interrupted)?;
    }
    if crawl.truncated {
        writeln!(out, "\n  {}", words.truncated)?;
    }

    let mut by_code: HashMap<&str, Vec<&Issue>> = HashMap::new();
    for issue in issues {
        by_code.entry(issue.code).or_default().push(issue);
    }

    for severity in SEVERITIES {
        let rules: Vec<_> = RULES
            .iter()
            .filter(|rule| rule.severity == severity && by_code.contains_key(rule.code))
            .collect();
        if rules.is_empty() {
            continue;
        }
        let style = severity_style(severity);
        writeln!(out, "\n{style}{}{style:#}", words.heading(severity))?;
        for rule in rules {
            let found = &by_code[rule.code];
            writeln!(
                out,
                "  {style}{:>4}{style:#}  {}  {DIM}{}{DIM:#}",
                num(found.len()),
                title_for(rule, lang),
                rule.code
            )?;
            for issue in found.iter().take(examples) {
                let detail = issue.data.phrase(lang);
                if detail.is_empty() {
                    writeln!(out, "        {}", issue.url)?;
                } else {
                    writeln!(out, "        {}  {DIM}{detail}{DIM:#}", issue.url)?;
                }
            }
            if found.len() > examples && examples > 0 {
                writeln!(
                    out,
                    "        {DIM}… {}{DIM:#}",
                    screen::and_more(found.len() - examples, lang)
                )?;
            }
        }
    }

    writeln!(out)?;
    if issues.is_empty() {
        writeln!(out, "{BOLD}{}{BOLD:#}", words.no_issues)?;
    } else {
        writeln!(
            out,
            "{BOLD}{}, {}, {}{BOLD:#}",
            words.errors.count(s.errors, lang),
            words.warnings.count(s.warnings, lang),
            words.notices.count(s.notices, lang)
        )?;
    }
    Ok(())
}

/// Print every rule, grouped by severity: `crawlroad explain`.
pub fn print_rules(lang: Lang) {
    let _ = write_rules(&mut anstream::stdout().lock(), lang);
}

fn write_rules(out: &mut impl Write, lang: Lang) -> std::io::Result<()> {
    let width = RULES.iter().map(|rule| rule.code.len()).max().unwrap_or(0);
    for severity in SEVERITIES {
        let style = severity_style(severity);
        writeln!(
            out,
            "\n{style}{}{style:#}",
            Words::of(lang).heading(severity)
        )?;
        for rule in RULES.iter().filter(|rule| rule.severity == severity) {
            writeln!(out, "  {:<width$}  {}", rule.code, title_for(rule, lang))?;
        }
    }
    writeln!(out, "\n{}", screen::explain_hint(lang))
}

/// Print what a rule means, why it matters and how to fix it:
/// `crawlroad explain <RULE>`.
pub fn print_explanation(rule: &Rule, lang: Lang) {
    let _ = write_explanation(&mut anstream::stdout().lock(), rule, lang);
}

fn write_explanation(out: &mut impl Write, rule: &Rule, lang: Lang) -> std::io::Result<()> {
    const WIDTH: usize = 76;
    let words = Words::of(lang);
    let explanation = explanation_for(rule.code, lang).expect("every rule is explained");
    let style = severity_style(rule.severity);
    writeln!(out, "\n{BOLD}{}{BOLD:#}", title_for(rule, lang))?;
    writeln!(
        out,
        "{style}{}{style:#}  {DIM}{}{DIM:#}",
        words.severity(rule.severity),
        rule.code
    )?;
    for (heading, text) in [
        (words.meaning, explanation.meaning),
        (words.why, explanation.why),
        (words.fix, explanation.fix),
    ] {
        writeln!(out, "\n{BOLD}{heading}{BOLD:#}")?;
        for line in wrap(text, WIDTH) {
            writeln!(out, "  {line}")?;
        }
    }
    writeln!(out)
}

/// Break `text` into lines of up to `width` characters. Code between
/// backticks stays in one piece, so that it can be copied.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut in_code = false;
    for word in text.split(' ') {
        match pieces.last_mut() {
            Some(piece) if in_code => {
                piece.push(' ');
                piece.push_str(word);
            }
            _ => pieces.push(word.to_string()),
        }
        in_code ^= word.matches('`').count() % 2 == 1;
    }

    let mut lines: Vec<String> = Vec::new();
    for piece in pieces {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + piece.chars().count() <= width => {
                line.push(' ');
                line.push_str(&piece);
            }
            _ => lines.push(piece),
        }
    }
    lines
}

fn opt<T: ToString>(value: &Option<T>) -> String {
    value.as_ref().map(T::to_string).unwrap_or_default()
}

fn flag(value: bool) -> String {
    if value { "yes" } else { "no" }.to_string()
}

#[derive(Serialize)]
struct JsonReport<'a> {
    tool: &'static str,
    version: &'static str,
    summary: Summary,
    issues: &'a [Issue],
    crawl: &'a CrawlResult,
}

/// Write `report.html` (in `lang`), `pages.csv`, `links.csv`, `issues.csv`
/// and `crawl.json` to `dir`. The last four are data: they are the same
/// whatever the language.
pub fn write_files(dir: &Path, crawl: &CrawlResult, issues: &[Issue], lang: Lang) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;

    let path = dir.join("report.html");
    let mut writer = std::io::BufWriter::new(
        fs::File::create(&path).with_context(|| format!("could not write {}", path.display()))?,
    );
    html::write(&mut writer, crawl, issues, lang)
        .and_then(|()| writer.flush())
        .with_context(|| format!("could not write {}", path.display()))?;

    // Pages linking to each URL.
    let mut inlinks: HashMap<&str, HashSet<&str>> = HashMap::new();
    for edge in crawl.edges.iter().filter(|e| e.from != e.to) {
        inlinks.entry(&edge.to).or_default().insert(&edge.from);
    }
    let status: HashMap<&str, String> = crawl
        .pages
        .iter()
        .map(|p| (p.url.as_str(), opt(&p.status)))
        .collect();

    let path = dir.join("pages.csv");
    let mut csv = csv::Writer::from_path(&path)
        .with_context(|| format!("could not write {}", path.display()))?;
    csv.write_record([
        "url",
        "internal",
        "status",
        "error",
        "content_type",
        "redirect_to",
        "depth",
        "response_ms",
        "size_bytes",
        "indexable",
        "not_indexable_because",
        "blocked_by_robots",
        "in_sitemap",
        "inlinks",
        "title",
        "title_length",
        "description",
        "description_length",
        "h1",
        "h1_count",
        "h2_count",
        "canonical",
        "meta_robots",
        "x_robots_tag",
        "lang",
        "word_count",
        "images",
        "images_missing_alt",
        "internal_links",
        "external_links",
        "hreflang_count",
        "json_ld_count",
        "content_hash",
    ])?;
    for page in &crawl.pages {
        let (indexable, reason) = page.indexability();
        let html = page.html.clone().unwrap_or_default();
        let has_html = page.html.is_some();
        let num = |n: usize| {
            if has_html {
                n.to_string()
            } else {
                String::new()
            }
        };
        csv.write_record([
            page.url.clone(),
            flag(page.internal),
            opt(&page.status),
            opt(&page.error),
            opt(&page.content_type),
            opt(&page.redirect_to),
            opt(&page.depth),
            opt(&page.response_ms),
            opt(&page.size_bytes),
            if page.internal {
                flag(indexable)
            } else {
                String::new()
            },
            if page.internal {
                reason.to_string()
            } else {
                String::new()
            },
            flag(page.blocked_by_robots),
            flag(page.in_sitemap),
            inlinks
                .get(page.url.as_str())
                .map_or(0, HashSet::len)
                .to_string(),
            opt(&html.title),
            html.title
                .as_ref()
                .map_or(String::new(), |t| t.chars().count().to_string()),
            opt(&html.description),
            html.description
                .as_ref()
                .map_or(String::new(), |d| d.chars().count().to_string()),
            html.h1.first().cloned().unwrap_or_default(),
            num(html.h1.len()),
            num(html.h2_count),
            opt(&html.canonical),
            opt(&html.meta_robots),
            opt(&page.x_robots_tag),
            opt(&html.lang),
            num(html.word_count),
            num(html.image_count),
            num(html.images_missing_alt),
            num(html.internal_links),
            num(html.external_links),
            num(html.hreflang.len()),
            num(html.json_ld_count),
            html.content_hash.clone(),
        ])?;
    }
    csv.flush()?;

    let path = dir.join("links.csv");
    let mut csv = csv::Writer::from_path(&path)
        .with_context(|| format!("could not write {}", path.display()))?;
    csv.write_record([
        "from",
        "to",
        "kind",
        "text",
        "nofollow",
        "internal",
        "target_status",
    ])?;
    for edge in &crawl.edges {
        csv.write_record([
            edge.from.as_str(),
            edge.to.as_str(),
            edge.kind.as_str(),
            edge.text.as_str(),
            &flag(edge.nofollow),
            &flag(edge.internal),
            status.get(edge.to.as_str()).map_or("", String::as_str),
        ])?;
    }
    csv.flush()?;

    let path = dir.join("issues.csv");
    let mut csv = csv::Writer::from_path(&path)
        .with_context(|| format!("could not write {}", path.display()))?;
    csv.write_record(["severity", "code", "url", "detail"])?;
    for issue in issues {
        csv.write_record([
            issue.severity.as_str(),
            issue.code,
            issue.url.as_str(),
            issue.detail.as_str(),
        ])?;
    }
    csv.flush()?;

    let path = dir.join("crawl.json");
    let report = JsonReport {
        tool: NAME,
        version: env!("CARGO_PKG_VERSION"),
        summary: Summary::new(crawl, issues),
        issues,
        crawl,
    };
    let file =
        fs::File::create(&path).with_context(|| format!("could not write {}", path.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, &report)?;
    writer.flush()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_keeps_code_in_one_piece() {
        assert_eq!(
            wrap("Add `<html lang=\"en\">` to it.", 12),
            vec!["Add", "`<html lang=\"en\">`", "to it."]
        );
        assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
        assert_eq!(wrap("one two three", 80), vec!["one two three"]);
    }
}
