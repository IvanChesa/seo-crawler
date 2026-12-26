//! The summary printed on screen and the files written with `--output`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use anstyle::{AnsiColor, Style};
use anyhow::{Context, Result};
use serde::Serialize;

use crate::checks::{Issue, RULES, Rule, Severity};
use crate::explanations::{Explanation, Lang, explanation_for};
use crate::model::CrawlResult;
use crate::{BRAND, NAME};

mod html;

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

const HEADINGS: [(Severity, &str); 3] = [
    (Severity::Error, "ERRORS"),
    (Severity::Warning, "WARNINGS"),
    (Severity::Notice, "NOTICES"),
];

fn severity_style(severity: Severity) -> Style {
    let color = match severity {
        Severity::Error => AnsiColor::Red,
        Severity::Warning => AnsiColor::Yellow,
        Severity::Notice => AnsiColor::Cyan,
    };
    Style::new().bold().fg_color(Some(color.into()))
}

fn count(n: usize, singular: &str) -> String {
    if n == 1 {
        format!("1 {singular}")
    } else {
        format!("{n} {singular}s")
    }
}

/// Print the result of the crawl. Up to `examples` URLs are shown per rule.
pub fn print_summary(crawl: &CrawlResult, issues: &[Issue], examples: usize) {
    let mut out = anstream::stdout().lock();
    // A closed pipe (`crawlroad … | head`) is not worth a panic.
    let _ = write_summary(&mut out, crawl, issues, examples);
}

fn write_summary(
    out: &mut impl Write,
    crawl: &CrawlResult,
    issues: &[Issue],
    examples: usize,
) -> std::io::Result<()> {
    let s = Summary::new(crawl, issues);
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
    row(
        out,
        "URLs crawled",
        format!(
            "{} in {:.1} s",
            s.internal_urls,
            crawl.duration.as_secs_f64()
        ),
    )?;
    row(
        out,
        "HTML pages",
        format!("{} ({} indexable)", s.html_pages, s.indexable_pages),
    )?;
    row(out, "Redirects (3xx)", s.redirects.to_string())?;
    row(out, "Client errors (4xx)", s.client_errors.to_string())?;
    row(out, "Server errors (5xx)", s.server_errors.to_string())?;
    row(out, "Failed requests", s.failed_requests.to_string())?;
    row(out, "Blocked by robots", s.blocked_by_robots.to_string())?;
    if s.external_urls_checked > 0 {
        row(out, "External URLs", s.external_urls_checked.to_string())?;
    }
    if let Some(robots) = &crawl.robots {
        let mut text = match robots.status {
            Some(status) => status.to_string(),
            None => "could not be fetched".into(),
        };
        if let Some(delay) = robots.crawl_delay_secs {
            text.push_str(&format!(" (asks for {delay} s between requests)"));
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
            "not found".to_string()
        } else {
            format!(
                "{}, {}",
                count(found, "file"),
                count(crawl.sitemap_urls, "URL")
            )
        };
        row(out, "Sitemap", text)?;
    }

    if crawl.interrupted {
        writeln!(
            out,
            "\n  Stopped before the end: the figures below are partial."
        )?;
    }
    if crawl.truncated {
        writeln!(
            out,
            "\n  The page limit was reached: raise --max-pages to crawl the whole site."
        )?;
    }

    let mut by_code: HashMap<&str, Vec<&Issue>> = HashMap::new();
    for issue in issues {
        by_code.entry(issue.code).or_default().push(issue);
    }

    for (severity, heading) in HEADINGS {
        let rules: Vec<_> = RULES
            .iter()
            .filter(|rule| rule.severity == severity && by_code.contains_key(rule.code))
            .collect();
        if rules.is_empty() {
            continue;
        }
        let style = severity_style(severity);
        writeln!(out, "\n{style}{heading}{style:#}")?;
        for rule in rules {
            let found = &by_code[rule.code];
            writeln!(
                out,
                "  {style}{:>4}{style:#}  {}  {DIM}{}{DIM:#}",
                found.len(),
                rule.title,
                rule.code
            )?;
            for issue in found.iter().take(examples) {
                if issue.detail.is_empty() {
                    writeln!(out, "        {}", issue.url)?;
                } else {
                    writeln!(out, "        {}  {DIM}{}{DIM:#}", issue.url, issue.detail)?;
                }
            }
            if found.len() > examples && examples > 0 {
                writeln!(
                    out,
                    "        {DIM}… and {} more{DIM:#}",
                    found.len() - examples
                )?;
            }
        }
    }

    writeln!(out)?;
    if issues.is_empty() {
        writeln!(out, "{BOLD}No issues found.{BOLD:#}")?;
    } else {
        writeln!(
            out,
            "{BOLD}{}, {}, {}{BOLD:#}",
            count(s.errors, "error"),
            count(s.warnings, "warning"),
            count(s.notices, "notice")
        )?;
    }
    Ok(())
}

/// Print every rule, grouped by severity: `crawlroad explain`.
pub fn print_rules() {
    let _ = write_rules(&mut anstream::stdout().lock());
}

fn write_rules(out: &mut impl Write) -> std::io::Result<()> {
    let width = RULES.iter().map(|rule| rule.code.len()).max().unwrap_or(0);
    for (severity, heading) in HEADINGS {
        let style = severity_style(severity);
        writeln!(out, "\n{style}{heading}{style:#}")?;
        for rule in RULES.iter().filter(|rule| rule.severity == severity) {
            writeln!(out, "  {:<width$}  {}", rule.code, rule.title)?;
        }
    }
    writeln!(
        out,
        "\nRun '{NAME} explain <RULE>' to see what one means and how to fix it."
    )
}

/// Print what a rule means, why it matters and how to fix it:
/// `crawlroad explain <RULE>`.
pub fn print_explanation(rule: &Rule, lang: Lang) {
    if let Some(explanation) = explanation_for(rule.code, lang) {
        let _ = write_explanation(&mut anstream::stdout().lock(), rule, explanation);
    }
}

fn write_explanation(
    out: &mut impl Write,
    rule: &Rule,
    explanation: &Explanation,
) -> std::io::Result<()> {
    const WIDTH: usize = 76;
    let style = severity_style(rule.severity);
    writeln!(out, "\n{BOLD}{}{BOLD:#}", rule.title)?;
    writeln!(
        out,
        "{style}{}{style:#}  {DIM}{}{DIM:#}",
        rule.severity.as_str(),
        rule.code
    )?;
    for (heading, text) in [
        ("What it means", explanation.meaning),
        ("Why it matters", explanation.why),
        ("How to fix it", explanation.fix),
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
/// and `crawl.json` to `dir`.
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
