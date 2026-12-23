//! robots.txt: what we may fetch, how fast, and where the sitemaps are.

use std::time::Duration;

use texting_robots::Robot;

use crate::config::ROBOTS_AGENT;

pub struct Robots {
    rules: Rules,
    pub crawl_delay: Option<Duration>,
    pub sitemaps: Vec<String>,
    /// HTTP status of the robots.txt request, `None` if it failed.
    pub status: Option<u16>,
}

enum Rules {
    AllowAll,
    DisallowAll,
    Parsed(Box<Robot>),
}

impl Robots {
    pub fn allow_all(status: Option<u16>) -> Self {
        Self {
            rules: Rules::AllowAll,
            crawl_delay: None,
            sitemaps: Vec::new(),
            status,
        }
    }

    /// Interpret the robots.txt response the way search engines do:
    ///
    /// * 2xx: parse the rules.
    /// * 4xx: there is no robots.txt, everything is allowed.
    /// * 5xx: the site is having trouble, stay away.
    pub fn from_response(status: u16, body: &[u8]) -> Self {
        match status {
            200..=299 => match Robot::new(ROBOTS_AGENT, body) {
                Ok(robot) => Self {
                    crawl_delay: robot
                        .delay
                        .filter(|secs| secs.is_finite() && *secs > 0.0)
                        .map(Duration::from_secs_f32),
                    sitemaps: robot.sitemaps.clone(),
                    rules: Rules::Parsed(Box::new(robot)),
                    status: Some(status),
                },
                Err(_) => Self::allow_all(Some(status)),
            },
            500..=599 => Self {
                rules: Rules::DisallowAll,
                crawl_delay: None,
                sitemaps: Vec::new(),
                status: Some(status),
            },
            _ => Self::allow_all(Some(status)),
        }
    }

    pub fn allowed(&self, url: &str) -> bool {
        match &self.rules {
            Rules::AllowAll => true,
            Rules::DisallowAll => false,
            Rules::Parsed(robot) => robot.allowed(url),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TXT: &[u8] = b"User-agent: *\nDisallow: /private/\nAllow: /private/ok\nCrawl-delay: 2\n\nUser-agent: otherbot\nDisallow: /\n\nSitemap: https://a.com/sitemap.xml\n";

    #[test]
    fn parses_rules_delay_and_sitemaps() {
        let r = Robots::from_response(200, TXT);
        assert!(r.allowed("https://a.com/"));
        assert!(!r.allowed("https://a.com/private/x"));
        assert!(r.allowed("https://a.com/private/ok"));
        assert_eq!(r.crawl_delay, Some(Duration::from_secs(2)));
        assert_eq!(r.sitemaps, vec!["https://a.com/sitemap.xml"]);
    }

    #[test]
    fn own_group_wins_over_wildcard() {
        let r = Robots::from_response(
            200,
            b"User-agent: *\nDisallow: /\n\nUser-agent: seo-crawler\nDisallow: /no\n",
        );
        assert!(r.allowed("https://a.com/yes"));
        assert!(!r.allowed("https://a.com/no"));
    }

    #[test]
    fn missing_file_allows_and_server_error_blocks() {
        assert!(Robots::from_response(404, b"").allowed("https://a.com/x"));
        assert!(!Robots::from_response(503, b"").allowed("https://a.com/x"));
    }
}
