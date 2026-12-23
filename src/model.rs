//! What the crawler records. Nothing here judges; see `checks` for that.

use std::time::Duration;

use serde::Serialize;

use crate::config::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    /// `<a href>`
    Anchor,
    /// `<img src>`
    Image,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkKind::Anchor => "anchor",
            LinkKind::Image => "image",
        }
    }
}

/// A link as found in the HTML, already resolved to an absolute URL.
#[derive(Debug, Clone)]
pub struct Link {
    pub url: String,
    pub kind: LinkKind,
    /// Anchor text, or the `alt` text for images.
    pub text: String,
    pub nofollow: bool,
}

/// A link between two URLs of the crawl.
#[derive(Debug, Clone, Serialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: LinkKind,
    pub text: String,
    pub nofollow: bool,
    /// Whether `to` is inside the crawled site.
    pub internal: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hreflang {
    pub lang: String,
    pub href: String,
}

/// Everything read from the HTML of one page.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HtmlData {
    pub title: Option<String>,
    pub title_count: usize,
    pub description: Option<String>,
    pub description_count: usize,
    pub meta_robots: Option<String>,
    pub canonical: Option<String>,
    pub canonical_count: usize,
    pub h1: Vec<String>,
    pub h2_count: usize,
    pub lang: Option<String>,
    pub has_viewport: bool,
    pub hreflang: Vec<Hreflang>,
    pub word_count: usize,
    pub image_count: usize,
    pub images_missing_alt: usize,
    pub json_ld_count: usize,
    pub has_open_graph: bool,
    /// `http://` resources loaded by an `https://` page.
    pub mixed_content: usize,
    /// Hash of the visible text, to spot pages with identical content.
    pub content_hash: String,
    /// Distinct internal / external `<a>` targets.
    pub internal_links: usize,
    pub external_links: usize,
    /// Moved into [`Edge`]s by the crawler.
    #[serde(skip)]
    pub links: Vec<Link>,
}

/// One URL the crawler knows about.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Page {
    pub url: String,
    pub internal: bool,
    /// Clicks from the start URL. `None` when the URL was only found in a
    /// sitemap (nothing links to it).
    pub depth: Option<u32>,
    pub status: Option<u16>,
    /// Why the request failed, when it did.
    pub error: Option<String>,
    pub content_type: Option<String>,
    pub redirect_to: Option<String>,
    /// Time until the response headers arrived.
    pub response_ms: Option<u64>,
    pub size_bytes: Option<u64>,
    /// Not requested because robots.txt forbids it.
    pub blocked_by_robots: bool,
    pub in_sitemap: bool,
    pub x_robots_tag: Option<String>,
    pub html: Option<HtmlData>,
}

impl Page {
    pub fn is_redirect(&self) -> bool {
        matches!(self.status, Some(300..=399)) && self.redirect_to.is_some()
    }

    pub fn is_broken(&self) -> bool {
        matches!(self.status, Some(400..=599)) || (self.status.is_none() && self.error.is_some())
    }

    /// `noindex` (or `none`) in the meta robots tag or the X-Robots-Tag header.
    pub fn noindex(&self) -> bool {
        let meta = self.html.as_ref().and_then(|h| h.meta_robots.as_deref());
        [meta, self.x_robots_tag.as_deref()]
            .into_iter()
            .flatten()
            .any(has_noindex)
    }

    /// Whether a search engine could index this URL, and if not, why.
    pub fn indexability(&self) -> (bool, &'static str) {
        if self.blocked_by_robots {
            return (false, "blocked by robots.txt");
        }
        if self.is_redirect() {
            return (false, "redirect");
        }
        match self.status {
            None => return (false, "request failed"),
            Some(200) => {}
            Some(_) => return (false, "non-200 status"),
        }
        if self.noindex() {
            return (false, "noindex");
        }
        if let Some(html) = &self.html
            && let Some(canonical) = &html.canonical
            && canonical != &self.url
        {
            return (false, "canonicalised");
        }
        (true, "")
    }
}

fn has_noindex(directives: &str) -> bool {
    directives
        .split([',', ':'])
        .map(|d| d.trim().to_ascii_lowercase())
        .any(|d| d == "noindex" || d == "none")
}

#[derive(Debug, Clone, Serialize)]
pub struct SitemapFile {
    pub url: String,
    pub status: Option<u16>,
    pub is_index: bool,
    /// Entries listed in this file.
    pub entries: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RobotsInfo {
    pub url: String,
    /// HTTP status of robots.txt; `None` when it was not requested or the
    /// request failed.
    pub status: Option<u16>,
    pub crawl_delay_secs: Option<f32>,
}

/// The full record of a crawl.
#[derive(Debug, Clone, Serialize)]
pub struct CrawlResult {
    pub seed: String,
    /// When the crawl started, in the time zone of the computer that ran it:
    /// `2026-12-23T12:00:16+01:00`.
    pub started: String,
    pub settings: Settings,
    /// The command that repeats this crawl. See [`Settings::command`].
    pub command: String,
    pub pages: Vec<Page>,
    pub edges: Vec<Edge>,
    pub robots: Option<RobotsInfo>,
    pub sitemaps: Vec<SitemapFile>,
    /// Distinct in-scope URLs listed across all sitemaps.
    pub sitemap_urls: usize,
    #[serde(serialize_with = "as_secs")]
    pub duration: Duration,
    /// `max_pages` was reached before the site was fully crawled.
    pub truncated: bool,
    /// Stopped by the user (Ctrl-C).
    pub interrupted: bool,
}

fn as_secs<S: serde::Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64((d.as_secs_f64() * 100.0).round() / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_page() -> Page {
        Page {
            url: "https://a.com/".into(),
            internal: true,
            status: Some(200),
            html: Some(HtmlData::default()),
            ..Page::default()
        }
    }

    #[test]
    fn indexable_by_default() {
        assert_eq!(ok_page().indexability(), (true, ""));
    }

    #[test]
    fn noindex_from_meta_or_header() {
        let mut p = ok_page();
        p.html.as_mut().unwrap().meta_robots = Some("NOINDEX, follow".into());
        assert_eq!(p.indexability(), (false, "noindex"));

        let mut p = ok_page();
        p.x_robots_tag = Some("googlebot: none".into());
        assert_eq!(p.indexability(), (false, "noindex"));

        let mut p = ok_page();
        p.html.as_mut().unwrap().meta_robots = Some("index, nofollow".into());
        assert!(p.indexability().0);
    }

    #[test]
    fn canonical_elsewhere_is_not_indexable() {
        let mut p = ok_page();
        p.html.as_mut().unwrap().canonical = Some("https://a.com/other".into());
        assert_eq!(p.indexability(), (false, "canonicalised"));
        p.html.as_mut().unwrap().canonical = Some("https://a.com/".into());
        assert!(p.indexability().0);
    }
}
