use std::time::Duration;

use regex::Regex;
use url::Url;

/// Token matched against `User-agent:` lines in robots.txt.
pub const ROBOTS_AGENT: &str = "seo-crawler";

pub fn default_user_agent() -> String {
    format!(
        "seo-crawler/{} (+https://github.com/IvanChesa/seo-crawler)",
        env!("CARGO_PKG_VERSION")
    )
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Where the crawl starts. Its host defines what counts as "internal".
    pub seed: Url,
    /// Requests in flight at the same time.
    pub concurrency: usize,
    /// Minimum time between two requests to the same host.
    pub delay: Duration,
    /// Stop after fetching this many internal URLs.
    pub max_pages: usize,
    /// Do not follow links deeper than this many clicks from the seed.
    pub max_depth: Option<u32>,
    /// Total time allowed for one request.
    pub timeout: Duration,
    pub user_agent: String,
    /// Obey robots.txt (rules and crawl-delay).
    pub respect_robots: bool,
    /// Read the XML sitemaps and compare them with what the crawl finds.
    pub use_sitemaps: bool,
    /// Also request external link targets to see whether they are broken.
    pub check_external: bool,
    /// Treat subdomains of the seed host as internal.
    pub include_subdomains: bool,
    /// Only follow internal links matching one of these (if any are given).
    pub include: Vec<Regex>,
    /// Never follow internal links matching one of these.
    pub exclude: Vec<Regex>,
    /// HTML bodies are cut at this size.
    pub max_body_bytes: usize,
}

impl Config {
    pub fn new(seed: Url) -> Self {
        Self {
            seed,
            concurrency: 5,
            delay: Duration::ZERO,
            max_pages: 10_000,
            max_depth: None,
            timeout: Duration::from_secs(20),
            user_agent: default_user_agent(),
            respect_robots: true,
            use_sitemaps: true,
            check_external: false,
            include_subdomains: false,
            include: Vec::new(),
            exclude: Vec::new(),
            max_body_bytes: 10 * 1024 * 1024,
        }
    }

    /// Whether the crawl is meant to reach every page of the site. With a
    /// depth limit or URL filters, a page the crawl did not reach says
    /// nothing about the site.
    pub fn covers_whole_site(&self) -> bool {
        self.max_depth.is_none() && self.include.is_empty() && self.exclude.is_empty()
    }

    /// Whether the include/exclude filters let this URL be crawled.
    pub fn passes_filters(&self, url: &str) -> bool {
        if self.exclude.iter().any(|re| re.is_match(url)) {
            return false;
        }
        self.include.is_empty() || self.include.iter().any(|re| re.is_match(url))
    }
}
