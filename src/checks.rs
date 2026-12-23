//! Turns the record of a crawl into a list of issues.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use url::Url;

use crate::detail::{Answer, Detail, LinkedFrom, Tag};
use crate::model::{CrawlResult, Edge, LinkKind, Page};
use crate::urls;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Broken for users or search engines. Fix first.
    Error,
    /// Probably hurting; worth a look.
    Warning,
    /// Good to know. Often intentional.
    Notice,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Notice => "notice",
        }
    }
}

pub struct Rule {
    pub code: &'static str,
    pub severity: Severity,
    pub title: &'static str,
}

const fn rule(code: &'static str, severity: Severity, title: &'static str) -> Rule {
    Rule {
        code,
        severity,
        title,
    }
}

/// Every check seo-crawler knows, in the order they are reported.
pub const RULES: &[Rule] = &[
    rule(
        "broken-page",
        Severity::Error,
        "Internal URL answers with a 4xx or 5xx error",
    ),
    rule(
        "fetch-error",
        Severity::Error,
        "Internal URL could not be fetched",
    ),
    rule("redirect-loop", Severity::Error, "Redirect that never ends"),
    rule("missing-title", Severity::Error, "Page without a <title>"),
    rule(
        "canonical-broken",
        Severity::Error,
        "Canonical points to a URL that is not a 200 page",
    ),
    rule(
        "noindex-in-sitemap",
        Severity::Error,
        "Sitemap lists a noindex page",
    ),
    rule(
        "sitemap-non-200",
        Severity::Error,
        "Sitemap lists a URL that does not answer 200",
    ),
    rule(
        "mixed-content",
        Severity::Error,
        "HTTPS page loads resources over HTTP",
    ),
    rule(
        "redirect-chain",
        Severity::Warning,
        "Redirect chain (two or more hops)",
    ),
    rule(
        "internal-redirect-link",
        Severity::Warning,
        "Internal links point to a URL that redirects",
    ),
    rule(
        "broken-external-link",
        Severity::Warning,
        "External link target answers with an error",
    ),
    rule(
        "duplicate-title",
        Severity::Warning,
        "Same <title> on several indexable pages",
    ),
    rule(
        "duplicate-description",
        Severity::Warning,
        "Same meta description on several indexable pages",
    ),
    rule(
        "duplicate-content",
        Severity::Warning,
        "Identical text on several indexable pages",
    ),
    rule(
        "multiple-titles",
        Severity::Warning,
        "More than one <title>",
    ),
    rule(
        "multiple-descriptions",
        Severity::Warning,
        "More than one meta description",
    ),
    rule(
        "multiple-canonicals",
        Severity::Warning,
        "More than one canonical",
    ),
    rule(
        "missing-description",
        Severity::Warning,
        "Page without a meta description",
    ),
    rule("missing-h1", Severity::Warning, "Page without an <h1>"),
    rule(
        "orphan-page",
        Severity::Warning,
        "In the sitemap, but no page links to it",
    ),
    rule(
        "http-page",
        Severity::Warning,
        "Page served over plain HTTP",
    ),
    rule(
        "image-missing-alt",
        Severity::Warning,
        "Images without an alt attribute",
    ),
    rule(
        "missing-lang",
        Severity::Warning,
        "No lang attribute on <html>",
    ),
    rule(
        "missing-viewport",
        Severity::Warning,
        "No viewport meta tag (not mobile-friendly)",
    ),
    rule(
        "title-too-long",
        Severity::Notice,
        "Title longer than 60 characters",
    ),
    rule(
        "title-too-short",
        Severity::Notice,
        "Title shorter than 20 characters",
    ),
    rule(
        "description-too-long",
        Severity::Notice,
        "Meta description longer than 160 characters",
    ),
    rule(
        "description-too-short",
        Severity::Notice,
        "Meta description shorter than 70 characters",
    ),
    rule("multiple-h1", Severity::Notice, "More than one <h1>"),
    rule(
        "missing-canonical",
        Severity::Notice,
        "Page without a canonical",
    ),
    rule(
        "canonicalised",
        Severity::Notice,
        "Canonical points to a different URL",
    ),
    rule("noindex", Severity::Notice, "Page is noindex"),
    rule(
        "blocked-by-robots",
        Severity::Notice,
        "Linked internally but blocked by robots.txt",
    ),
    rule(
        "not-in-sitemap",
        Severity::Notice,
        "Indexable page missing from the sitemap",
    ),
    rule(
        "slow-response",
        Severity::Notice,
        "Server took more than 2 seconds to answer",
    ),
    rule(
        "deep-page",
        Severity::Notice,
        "More than 4 clicks away from the start page",
    ),
    rule("no-sitemap", Severity::Notice, "No XML sitemap found"),
    rule("no-robots-txt", Severity::Notice, "No robots.txt found"),
];

pub const TITLE_MAX: usize = 60;
pub const TITLE_MIN: usize = 20;
pub const DESCRIPTION_MAX: usize = 160;
pub const DESCRIPTION_MIN: usize = 70;
pub const SLOW_MS: u64 = 2000;
pub const DEEP_CLICKS: u32 = 4;

pub fn rule_for(code: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.code == code)
}

/// Rules someone may have meant by `input`, which is not a rule code: those
/// that contain it ("canonical") and those spelled almost like it
/// ("broken-pages"). Best match first.
pub fn similar_rules(input: &str) -> Vec<&'static Rule> {
    const MAX: usize = 5;
    const MIN_SIMILARITY: f64 = 0.7;
    let input = input.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    let mut found: Vec<(f64, &Rule)> = RULES
        .iter()
        .map(|rule| {
            let similarity = strsim::normalized_damerau_levenshtein(&input, rule.code);
            (similarity, rule)
        })
        .filter(|(similarity, rule)| {
            *similarity >= MIN_SIMILARITY || (input.len() >= 3 && rule.code.contains(&input))
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(MAX).map(|(_, rule)| rule).collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub severity: Severity,
    pub code: &'static str,
    pub url: String,
    /// What was found, as a phrase in English.
    pub detail: String,
    /// The same, as data.
    pub data: Detail,
}

#[derive(Default)]
struct Issues(Vec<Issue>);

impl Issues {
    fn add(&mut self, code: &'static str, url: &str, data: Detail) {
        let rule = rule_for(code).unwrap_or_else(|| panic!("unknown rule {code}"));
        self.0.push(Issue {
            severity: rule.severity,
            code: rule.code,
            url: url.to_string(),
            detail: data.to_string(),
            data,
        });
    }
}

/// The pages behind `sources`; `None` when nothing links to the URL.
fn linked_from(sources: &[&Edge]) -> Option<LinkedFrom> {
    let distinct: HashSet<&str> = sources.iter().map(|e| e.from.as_str()).collect();
    sources.first().map(|first| LinkedFrom {
        pages: distinct.len(),
        example: first.from.clone(),
    })
}

/// What `page` answered, and nothing else.
fn answer(page: &Page) -> Detail {
    Detail::Answer {
        answer: Answer::of(page),
        redirect_to: None,
        linked_from: None,
    }
}

/// What `page` answered, and the pages that link to it.
fn answer_and_links(page: &Page, sources: &[&Edge]) -> Detail {
    Detail::Answer {
        answer: Answer::of(page),
        redirect_to: None,
        linked_from: linked_from(sources),
    }
}

/// Flag every group of two or more indexable pages sharing `key`.
fn duplicates<'a>(
    issues: &mut Issues,
    code: &'static str,
    pages: &[&'a Page],
    key: impl Fn(&'a Page) -> Option<String>,
) {
    let mut groups: HashMap<String, Vec<&Page>> = HashMap::new();
    for &page in pages {
        if let Some(key) = key(page) {
            groups.entry(key).or_default().push(page);
        }
    }
    for group in groups.values().filter(|g| g.len() > 1) {
        for page in group {
            let other = group
                .iter()
                .find(|other| other.url != page.url)
                .map(|other| other.url.clone())
                .unwrap_or_default();
            issues.add(
                code,
                &page.url,
                Detail::Shared {
                    other_pages: group.len() - 1,
                    example: other,
                },
            );
        }
    }
}

/// The URLs a redirect goes through, from `page` to the last one known.
/// In a loop, the last URL is the first one that had already appeared.
fn redirect_path<'a>(page: &'a Page, by_url: &HashMap<&'a str, &'a Page>) -> (Vec<&'a str>, bool) {
    let mut path = vec![page.url.as_str()];
    let mut current = page;
    while let Some(next) = current.redirect_to.as_deref() {
        let looped = path.contains(&next);
        path.push(next);
        if looped {
            return (path, true);
        }
        match by_url.get(next) {
            Some(&next_page) if next_page.is_redirect() => current = next_page,
            _ => break,
        }
    }
    (path, false)
}

fn owned(urls: &[&str]) -> Vec<String> {
    urls.iter().map(|url| url.to_string()).collect()
}

/// Report the redirect loops that no chain leads into: every URL in them is
/// the target of another one, or of itself. `settled` holds the URLs of the
/// chains already followed.
///
/// Each loop is reported once, on its first URL in alphabetical order: the
/// order of the pages changes from one crawl to the next.
fn closed_loops<'a>(
    pages: &'a [Page],
    by_url: &HashMap<&'a str, &'a Page>,
    mut settled: HashSet<&'a str>,
    issues: &mut Issues,
) {
    for page in pages.iter().filter(|p| p.internal && p.is_redirect()) {
        if settled.contains(page.url.as_str()) {
            continue;
        }
        let (path, looped) = redirect_path(page, by_url);
        let known = path.iter().any(|url| settled.contains(url));
        settled.extend(&path);
        if !looped || known {
            continue;
        }
        // Leave out whatever comes before the loop, and the repeated URL.
        let (repeated, path) = path.split_last().expect("a path is never empty");
        let mut urls: Vec<&str> = path
            .iter()
            .copied()
            .skip_while(|url| url != repeated)
            .collect();
        let first = (0..urls.len())
            .filter(|&i| by_url[urls[i]].internal)
            .min_by_key(|&i| urls[i]);
        // A loop entirely on other sites is not this site's to fix.
        if let Some(first) = first {
            urls.rotate_left(first);
            urls.push(urls[0]);
            let redirect_path = owned(&urls);
            issues.add(
                "redirect-loop",
                urls[0],
                Detail::RedirectLoop { redirect_path },
            );
        }
    }
}

pub fn analyze(crawl: &CrawlResult) -> Vec<Issue> {
    let mut issues = Issues::default();
    let by_url: HashMap<&str, &Page> = crawl.pages.iter().map(|p| (p.url.as_str(), p)).collect();

    // Links pointing at each URL, self-links aside.
    let mut inlinks: HashMap<&str, Vec<&Edge>> = HashMap::new();
    for edge in crawl.edges.iter().filter(|e| e.from != e.to) {
        inlinks.entry(&edge.to).or_default().push(edge);
    }
    let no_links: Vec<&Edge> = Vec::new();

    let has_sitemap = crawl.sitemaps.iter().any(|s| s.status == Some(200));
    let redirect_targets: HashSet<&str> = crawl
        .pages
        .iter()
        .filter(|p| p.is_redirect())
        .filter_map(|p| p.redirect_to.as_deref())
        .collect();

    // URLs of the redirect chains already followed.
    let mut settled: HashSet<&str> = HashSet::new();

    let mut indexable: Vec<&Page> = Vec::new();

    for page in &crawl.pages {
        let url = page.url.as_str();
        let sources = inlinks.get(url).unwrap_or(&no_links);

        if !page.internal {
            if page.is_broken() {
                issues.add("broken-external-link", url, answer_and_links(page, sources));
            }
            continue;
        }

        if page.blocked_by_robots {
            if let Some(linked_from) = linked_from(sources) {
                issues.add("blocked-by-robots", url, Detail::Linked { linked_from });
            }
            continue;
        }

        if page.status.is_none() {
            issues.add("fetch-error", url, answer_and_links(page, sources));
            if page.in_sitemap {
                issues.add("sitemap-non-200", url, answer(page));
            }
            continue;
        }

        if page.is_broken() {
            issues.add("broken-page", url, answer_and_links(page, sources));
            if page.in_sitemap {
                issues.add("sitemap-non-200", url, answer(page));
            }
            continue;
        }

        if page.is_redirect() {
            if page.in_sitemap {
                issues.add(
                    "sitemap-non-200",
                    url,
                    Detail::Answer {
                        answer: Answer::of(page),
                        redirect_to: page.redirect_to.clone(),
                        linked_from: None,
                    },
                );
            }
            let anchors: Vec<&Edge> = sources
                .iter()
                .copied()
                .filter(|e| e.kind == LinkKind::Anchor)
                .collect();
            if !anchors.is_empty() {
                issues.add(
                    "internal-redirect-link",
                    url,
                    Detail::Answer {
                        answer: Answer::of(page),
                        redirect_to: page.redirect_to.clone(),
                        linked_from: linked_from(&anchors),
                    },
                );
            }
            // Report each chain once, from its first URL.
            if !redirect_targets.contains(url) {
                let (chain, looped) = redirect_path(page, &by_url);
                settled.extend(&chain);
                let hops = chain.len() - 1;
                let redirect_path = owned(&chain);
                if looped {
                    issues.add("redirect-loop", url, Detail::RedirectLoop { redirect_path });
                } else if hops >= 2 {
                    issues.add(
                        "redirect-chain",
                        url,
                        Detail::RedirectChain {
                            hops,
                            redirect_path,
                        },
                    );
                }
            }
            continue;
        }

        if page.in_sitemap && page.status != Some(200) {
            issues.add("sitemap-non-200", url, answer(page));
        }

        let Some(html) = page.html.as_ref().filter(|_| page.status == Some(200)) else {
            continue;
        };

        // Sites on one's own computer normally have no certificate.
        let local = Url::parse(url).is_ok_and(|url| urls::is_loopback(&url));
        if url.starts_with("http://") && !local {
            issues.add("http-page", url, Detail::None);
        }

        match &html.title {
            None => issues.add("missing-title", url, Detail::None),
            Some(title) => {
                let len = title.chars().count();
                let detail = || Detail::Length {
                    characters: len,
                    text: Some(title.clone()),
                };
                if len > TITLE_MAX {
                    issues.add("title-too-long", url, detail());
                } else if len < TITLE_MIN {
                    issues.add("title-too-short", url, detail());
                }
            }
        }
        if html.title_count > 1 {
            issues.add(
                "multiple-titles",
                url,
                Detail::Repeated {
                    tag: Tag::Title,
                    count: html.title_count,
                },
            );
        }

        match &html.description {
            None => issues.add("missing-description", url, Detail::None),
            Some(description) => {
                let len = description.chars().count();
                let detail = Detail::Length {
                    characters: len,
                    text: None,
                };
                if len > DESCRIPTION_MAX {
                    issues.add("description-too-long", url, detail);
                } else if len < DESCRIPTION_MIN {
                    issues.add("description-too-short", url, detail);
                }
            }
        }
        if html.description_count > 1 {
            issues.add(
                "multiple-descriptions",
                url,
                Detail::Repeated {
                    tag: Tag::Description,
                    count: html.description_count,
                },
            );
        }

        match html.h1.len() {
            0 => issues.add("missing-h1", url, Detail::None),
            1 => {}
            count => issues.add(
                "multiple-h1",
                url,
                Detail::Repeated {
                    tag: Tag::H1,
                    count,
                },
            ),
        }

        match &html.canonical {
            None => issues.add("missing-canonical", url, Detail::None),
            Some(canonical) if canonical != url => {
                issues.add(
                    "canonicalised",
                    url,
                    Detail::Canonical {
                        canonical: canonical.clone(),
                    },
                );
                if let Some(target) = by_url.get(canonical.as_str())
                    && target.status != Some(200)
                {
                    issues.add(
                        "canonical-broken",
                        url,
                        Detail::BrokenCanonical {
                            canonical: canonical.clone(),
                            canonical_answer: Answer::of(target),
                        },
                    );
                }
            }
            Some(_) => {}
        }
        if html.canonical_count > 1 {
            issues.add(
                "multiple-canonicals",
                url,
                Detail::Repeated {
                    tag: Tag::Canonical,
                    count: html.canonical_count,
                },
            );
        }

        if page.noindex() {
            issues.add("noindex", url, Detail::None);
            if page.in_sitemap {
                issues.add("noindex-in-sitemap", url, Detail::None);
            }
        }

        if html.images_missing_alt > 0 {
            issues.add(
                "image-missing-alt",
                url,
                Detail::ImagesMissingAlt {
                    images_missing_alt: html.images_missing_alt,
                    image_count: html.image_count,
                },
            );
        }
        if html.mixed_content > 0 {
            issues.add(
                "mixed-content",
                url,
                Detail::MixedContent {
                    mixed_content: html.mixed_content,
                },
            );
        }
        if html.lang.is_none() {
            issues.add("missing-lang", url, Detail::None);
        }
        if !html.has_viewport {
            issues.add("missing-viewport", url, Detail::None);
        }
        if let Some(response_ms) = page.response_ms.filter(|ms| *ms > SLOW_MS) {
            issues.add("slow-response", url, Detail::Slow { response_ms });
        }
        match page.depth {
            Some(depth) if depth > DEEP_CLICKS => {
                issues.add("deep-page", url, Detail::Deep { depth });
            }
            None if page.in_sitemap && !redirect_targets.contains(url) => {
                issues.add("orphan-page", url, Detail::None);
            }
            _ => {}
        }

        if page.indexability().0 {
            if has_sitemap && !page.in_sitemap {
                issues.add("not-in-sitemap", url, Detail::None);
            }
            indexable.push(page);
        }
    }

    closed_loops(&crawl.pages, &by_url, settled, &mut issues);

    duplicates(&mut issues, "duplicate-title", &indexable, |p| {
        p.html.as_ref()?.title.as_ref().map(|t| t.to_lowercase())
    });
    duplicates(&mut issues, "duplicate-description", &indexable, |p| {
        p.html
            .as_ref()?
            .description
            .as_ref()
            .map(|d| d.to_lowercase())
    });
    duplicates(&mut issues, "duplicate-content", &indexable, |p| {
        let html = p.html.as_ref()?;
        (html.word_count > 0).then(|| html.content_hash.clone())
    });

    if let Some(robots) = &crawl.robots
        && matches!(robots.status, Some(400..=499))
    {
        issues.add(
            "no-robots-txt",
            &robots.url,
            Detail::Answer {
                answer: Answer {
                    status: robots.status,
                    error: None,
                    blocked_by_robots: false,
                },
                redirect_to: None,
                linked_from: None,
            },
        );
    }
    if !crawl.sitemaps.is_empty() && !has_sitemap {
        let tried = crawl.sitemaps.iter().map(|s| s.url.clone()).collect();
        issues.add("no-sitemap", &crawl.seed, Detail::NoSitemap { tried });
    }

    // Stable, readable order: by rule, then by URL.
    let order: HashMap<&str, usize> = RULES.iter().enumerate().map(|(i, r)| (r.code, i)).collect();
    issues
        .0
        .sort_by(|a, b| (order[a.code], &a.url).cmp(&(order[b.code], &b.url)));
    issues.0
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::config::{Config, Settings};
    use crate::model::{HtmlData, SitemapFile};

    fn good(url: &str) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(1),
            status: Some(200),
            content_type: Some("text/html".into()),
            response_ms: Some(120),
            in_sitemap: true,
            html: Some(HtmlData {
                title: Some(format!("A perfectly reasonable title for {url}")),
                title_count: 1,
                description: Some(format!(
                    "A description that is long enough to pass the minimum length check, written for {url}."
                )),
                description_count: 1,
                canonical: Some(url.into()),
                canonical_count: 1,
                h1: vec!["Heading".into()],
                lang: Some("en".into()),
                has_viewport: true,
                word_count: 300,
                content_hash: url.into(),
                ..HtmlData::default()
            }),
            ..Page::default()
        }
    }

    fn status(url: &str, status: u16) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(1),
            status: Some(status),
            ..Page::default()
        }
    }

    fn redirect(url: &str, to: &str) -> Page {
        Page {
            redirect_to: Some(to.into()),
            ..status(url, 301)
        }
    }

    /// URL and detail of each `redirect-loop`.
    fn loops(issues: &[Issue]) -> Vec<(&str, &str)> {
        issues
            .iter()
            .filter(|i| i.code == "redirect-loop")
            .map(|i| (i.url.as_str(), i.detail.as_str()))
            .collect()
    }

    fn link(from: &str, to: &str) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind: LinkKind::Anchor,
            text: "x".into(),
            nofollow: false,
            internal: true,
        }
    }

    fn crawl(pages: Vec<Page>, edges: Vec<Edge>) -> CrawlResult {
        let seed = Url::parse("https://a.com/").unwrap();
        let settings = Settings::new(&Config::new(seed.clone()));
        CrawlResult {
            started: "2026-12-23T12:00:16+01:00".into(),
            command: settings.command(&seed),
            settings,
            seed: seed.into(),
            pages,
            edges,
            robots: None,
            sitemaps: vec![SitemapFile {
                url: "https://a.com/sitemap.xml".into(),
                status: Some(200),
                is_index: false,
                entries: 1,
                error: None,
            }],
            sitemap_urls: 1,
            duration: Duration::ZERO,
            truncated: false,
            interrupted: false,
        }
    }

    fn codes(issues: &[Issue], url: &str) -> Vec<&'static str> {
        issues
            .iter()
            .filter(|i| i.url == url)
            .map(|i| i.code)
            .collect()
    }

    #[test]
    fn rule_codes_are_unique() {
        let mut seen = HashSet::new();
        for rule in RULES {
            assert!(seen.insert(rule.code), "duplicate rule {}", rule.code);
        }
    }

    #[test]
    fn similar_rules_guess_what_was_meant() {
        let codes = |input| -> Vec<_> { similar_rules(input).iter().map(|r| r.code).collect() };
        assert_eq!(codes("broken-pages"), vec!["broken-page"]);
        assert_eq!(codes("Missing_Title")[0], "missing-title");
        assert_eq!(codes("canonicalized"), vec!["canonicalised"]);
        assert_eq!(codes("robots"), vec!["no-robots-txt", "blocked-by-robots"]);
        assert!(codes("hreflang").is_empty());
        assert!(codes("").is_empty());
    }

    #[test]
    fn a_healthy_page_raises_nothing() {
        let issues = analyze(&crawl(vec![good("https://a.com/")], vec![]));
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn broken_page_names_its_source() {
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), status("https://a.com/gone", 404)],
            vec![link("https://a.com/", "https://a.com/gone")],
        ));
        let issue = issues.iter().find(|i| i.code == "broken-page").unwrap();
        assert_eq!(issue.url, "https://a.com/gone");
        assert_eq!(issue.detail, "404; linked from 1 page, e.g. https://a.com/");
        assert_eq!(issue.severity, Severity::Error);
    }

    #[test]
    fn plain_http_is_reported_except_on_this_computer() {
        let found = |url: &str| codes(&analyze(&crawl(vec![good(url)], vec![])), url);
        assert_eq!(found("http://a.com/"), vec!["http-page"]);
        assert_eq!(found("http://localhost.a.com/"), vec!["http-page"]);
        for local in [
            "http://localhost:4173/",
            "http://shop.localhost/",
            "http://127.0.0.1:8080/",
            "http://127.1.2.3/",
            "http://[::1]:8080/",
        ] {
            assert!(found(local).is_empty(), "{local}");
        }
    }

    #[test]
    fn on_page_problems() {
        let mut page = good("https://a.com/");
        {
            let html = page.html.as_mut().unwrap();
            html.title = None;
            html.title_count = 0;
            html.description = Some("Too short.".into());
            html.h1.clear();
            html.canonical = None;
            html.lang = None;
            html.has_viewport = false;
            html.image_count = 4;
            html.images_missing_alt = 3;
            html.mixed_content = 1;
        }
        page.response_ms = Some(3500);
        page.depth = Some(6);
        let issues = analyze(&crawl(vec![page], vec![]));
        let mut found = codes(&issues, "https://a.com/");
        found.sort_unstable();
        assert_eq!(
            found,
            vec![
                "deep-page",
                "description-too-short",
                "image-missing-alt",
                "missing-canonical",
                "missing-h1",
                "missing-lang",
                "missing-title",
                "missing-viewport",
                "mixed-content",
                "slow-response",
            ]
        );
    }

    #[test]
    fn duplicates_only_count_indexable_pages() {
        let mut a = good("https://a.com/a");
        let mut b = good("https://a.com/b");
        let mut c = good("https://a.com/c");
        for page in [&mut a, &mut b, &mut c] {
            page.html.as_mut().unwrap().title = Some("The very same title on every page".into());
        }
        c.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        let issues = analyze(&crawl(vec![a, b, c], vec![]));
        assert_eq!(codes(&issues, "https://a.com/a"), vec!["duplicate-title"]);
        assert_eq!(codes(&issues, "https://a.com/b"), vec!["duplicate-title"]);
        assert_eq!(
            codes(&issues, "https://a.com/c"),
            vec!["noindex-in-sitemap", "noindex"]
        );
    }

    #[test]
    fn redirect_chain_is_reported_once_from_its_start() {
        let mut target = good("https://a.com/new");
        target.depth = Some(1);
        let mut first = redirect("https://a.com/old", "https://a.com/mid");
        first.in_sitemap = true;
        let issues = analyze(&crawl(
            vec![
                good("https://a.com/"),
                first,
                redirect("https://a.com/mid", "https://a.com/new"),
                target,
            ],
            vec![link("https://a.com/", "https://a.com/old")],
        ));
        let chains: Vec<_> = issues
            .iter()
            .filter(|i| i.code == "redirect-chain")
            .collect();
        assert_eq!(chains.len(), 1);
        assert_eq!(
            chains[0].detail,
            "2 hops: https://a.com/old -> https://a.com/mid -> https://a.com/new"
        );
        assert_eq!(
            codes(&issues, "https://a.com/old"),
            vec![
                "sitemap-non-200",
                "redirect-chain",
                "internal-redirect-link"
            ]
        );
        assert!(codes(&issues, "https://a.com/mid").is_empty());
    }

    #[test]
    fn redirect_loop_is_reported_from_the_url_that_leads_into_it() {
        // "a" would come first among the URLs of the loop.
        let issues = analyze(&crawl(
            vec![
                redirect("https://a.com/a", "https://a.com/b"),
                redirect("https://a.com/b", "https://a.com/a"),
                redirect("https://a.com/in", "https://a.com/a"),
            ],
            vec![link("https://a.com/", "https://a.com/a")],
        ));
        assert_eq!(
            loops(&issues),
            vec![(
                "https://a.com/in",
                "https://a.com/in -> https://a.com/a -> https://a.com/b -> https://a.com/a"
            )]
        );
        assert!(issues.iter().all(|i| i.code != "redirect-chain"));
    }

    #[test]
    fn redirect_loop_without_a_way_in_is_reported_once() {
        // Whatever order the pages were crawled in.
        let mut pages = vec![
            redirect("https://a.com/y", "https://a.com/z"),
            redirect("https://a.com/z", "https://a.com/x"),
            redirect("https://a.com/x", "https://a.com/y"),
        ];
        for _ in 0..pages.len() {
            pages.rotate_left(1);
            let issues = analyze(&crawl(
                pages.clone(),
                vec![link("https://a.com/", "https://a.com/y")],
            ));
            assert_eq!(
                loops(&issues),
                vec![(
                    "https://a.com/x",
                    "https://a.com/x -> https://a.com/y -> https://a.com/z -> https://a.com/x"
                )]
            );
            assert!(issues.iter().all(|i| i.code != "redirect-chain"));
        }
    }

    #[test]
    fn redirect_to_itself_is_a_loop() {
        let issues = analyze(&crawl(
            vec![
                redirect("https://a.com/self", "https://a.com/self"),
                // A second loop, to check that each one gets its own issue.
                redirect("https://a.com/x", "https://a.com/y"),
                redirect("https://a.com/y", "https://a.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![
                (
                    "https://a.com/self",
                    "https://a.com/self -> https://a.com/self"
                ),
                (
                    "https://a.com/x",
                    "https://a.com/x -> https://a.com/y -> https://a.com/x"
                ),
            ]
        );
    }

    #[test]
    fn redirect_loop_through_another_site() {
        let external = |url: &str, to: &str| Page {
            internal: false,
            ..redirect(url, to)
        };

        // Reported on the URL that belongs to this site.
        let issues = analyze(&crawl(
            vec![
                redirect("https://b.com/x", "https://a.com/x"),
                external("https://a.com/x", "https://b.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![(
                "https://b.com/x",
                "https://b.com/x -> https://a.com/x -> https://b.com/x"
            )]
        );

        // The only way in is a URL of another site, which gets no issues of
        // this kind: the loop is still reported, without what comes before.
        let issues = analyze(&crawl(
            vec![
                external("https://b.com/out", "https://a.com/in"),
                redirect("https://a.com/in", "https://a.com/x"),
                redirect("https://a.com/x", "https://a.com/x"),
            ],
            vec![],
        ));
        assert_eq!(
            loops(&issues),
            vec![("https://a.com/x", "https://a.com/x -> https://a.com/x")]
        );
    }

    #[test]
    fn sitemap_and_orphans() {
        let mut orphan = good("https://a.com/orphan");
        orphan.depth = None;
        let mut unlisted = good("https://a.com/unlisted");
        unlisted.in_sitemap = false;
        let mut canonicalised = good("https://a.com/dup");
        canonicalised.html.as_mut().unwrap().canonical = Some("https://a.com/gone".into());
        let mut gone = status("https://a.com/gone", 410);
        gone.in_sitemap = true;

        let issues = analyze(&crawl(vec![orphan, unlisted, canonicalised, gone], vec![]));
        assert_eq!(codes(&issues, "https://a.com/orphan"), vec!["orphan-page"]);
        assert_eq!(
            codes(&issues, "https://a.com/unlisted"),
            vec!["not-in-sitemap"]
        );
        assert_eq!(
            codes(&issues, "https://a.com/dup"),
            vec!["canonical-broken", "canonicalised"]
        );
        assert_eq!(
            codes(&issues, "https://a.com/gone"),
            vec!["broken-page", "sitemap-non-200"]
        );
    }

    #[test]
    fn external_and_blocked() {
        let mut external = status("https://other.com/x", 404);
        external.internal = false;
        let mut blocked = Page {
            url: "https://a.com/private".into(),
            internal: true,
            blocked_by_robots: true,
            ..Page::default()
        };
        blocked.depth = Some(1);
        let issues = analyze(&crawl(
            vec![good("https://a.com/"), external, blocked],
            vec![
                Edge {
                    internal: false,
                    ..link("https://a.com/", "https://other.com/x")
                },
                link("https://a.com/", "https://a.com/private"),
            ],
        ));
        assert_eq!(
            codes(&issues, "https://other.com/x"),
            vec!["broken-external-link"]
        );
        assert_eq!(
            codes(&issues, "https://a.com/private"),
            vec!["blocked-by-robots"]
        );
    }
}
