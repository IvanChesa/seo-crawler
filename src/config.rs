use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use serde::Serialize;
use url::Url;

use crate::{NAME, REPOSITORY};

/// Token matched against `User-agent:` lines in robots.txt.
pub const ROBOTS_AGENT: &str = NAME;

pub fn default_user_agent() -> String {
    format!("{NAME}/{} (+{REPOSITORY})", env!("CARGO_PKG_VERSION"))
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Where the crawl starts. Its host defines what counts as "internal".
    /// A user name and password in it are sent to its origin and are not
    /// recorded anywhere.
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

    /// Whether the start URL carries a user name or a password.
    pub fn has_credentials(&self) -> bool {
        !self.seed.username().is_empty() || self.seed.password().is_some()
    }

    /// `url` as it has to be requested: with the credentials of the start
    /// URL when it is on the same origin, the way a browser does it.
    pub fn authorized(&self, mut url: Url) -> Url {
        if self.has_credentials() && url.origin() == self.seed.origin() {
            let _ = url.set_username(self.seed.username());
            let _ = url.set_password(self.seed.password());
        }
        url
    }
}

/// How a crawl was run: what is saved with its results and shown in the
/// report. It holds nothing private: no credentials and no paths of this
/// computer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Settings {
    pub concurrency: usize,
    pub delay_ms: u64,
    pub max_pages: usize,
    pub max_depth: Option<u32>,
    pub timeout_secs: u64,
    pub user_agent: String,
    pub respect_robots: bool,
    pub use_sitemaps: bool,
    pub check_external: bool,
    pub include_subdomains: bool,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// The start URL came with a user name or a password (not saved).
    pub credentials: bool,
}

impl Settings {
    pub fn new(cfg: &Config) -> Self {
        let patterns = |list: &[Regex]| {
            list.iter()
                .map(|re| without_credentials(re.as_str()))
                .collect()
        };
        Self {
            concurrency: cfg.concurrency,
            delay_ms: cfg.delay.as_millis() as u64,
            max_pages: cfg.max_pages,
            max_depth: cfg.max_depth,
            timeout_secs: cfg.timeout.as_secs(),
            user_agent: without_credentials(&cfg.user_agent),
            respect_robots: cfg.respect_robots,
            use_sitemaps: cfg.use_sitemaps,
            check_external: cfg.check_external,
            include_subdomains: cfg.include_subdomains,
            include: patterns(&cfg.include),
            exclude: patterns(&cfg.exclude),
            credentials: cfg.has_credentials(),
        }
    }

    /// The command that repeats the crawl of `seed`.
    ///
    /// It is written from the settings, not copied from what was typed, so
    /// that it cannot carry a password or a folder of this computer. The
    /// options that say nothing about the crawl (`--quiet`, `--examples`,
    /// `--fail-on`) are left out, and `--output` always says `report`.
    pub fn command(&self, seed: &Url) -> String {
        let default = Settings::new(&Config::new(seed.clone()));
        let mut command = format!(
            "{NAME} {}",
            quoted(crate::urls::normalize(seed.clone()).as_str())
        );
        let mut option = |name: &str, value: Option<String>| {
            command.push(' ');
            command.push_str(name);
            if let Some(value) = value {
                command.push(' ');
                command.push_str(&quoted(&value));
            }
        };
        if self.concurrency != default.concurrency {
            option("--concurrency", Some(self.concurrency.to_string()));
        }
        if self.delay_ms != default.delay_ms {
            option("--delay", Some(self.delay_ms.to_string()));
        }
        if self.max_pages != default.max_pages {
            option("--max-pages", Some(self.max_pages.to_string()));
        }
        if let Some(depth) = self.max_depth {
            option("--max-depth", Some(depth.to_string()));
        }
        if self.timeout_secs != default.timeout_secs {
            option("--timeout", Some(self.timeout_secs.to_string()));
        }
        if self.user_agent != default.user_agent {
            option("--user-agent", Some(self.user_agent.clone()));
        }
        if !self.respect_robots {
            option("--ignore-robots", None);
        }
        if !self.use_sitemaps {
            option("--no-sitemap", None);
        }
        if self.check_external {
            option("--check-external", None);
        }
        if self.include_subdomains {
            option("--include-subdomains", None);
        }
        for pattern in &self.include {
            option("--include", Some(pattern.clone()));
        }
        for pattern in &self.exclude {
            option("--exclude", Some(pattern.clone()));
        }
        option("--output", Some("report".into()));
        command
    }
}

/// `text` without the `user:password@` of any URL in it, also when the URL
/// is part of a regular expression.
fn without_credentials(text: &str) -> String {
    static USERINFO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(:\\?/\\?/)[^/\s]*@").expect("valid regex"));
    USERINFO.replace_all(text, "$1").into_owned()
}

/// An argument as it has to be typed in PowerShell or in a Unix shell.
fn quoted(value: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:=+%".contains(c);
    if !value.is_empty() && value.chars().all(plain) {
        value.to_string()
    } else {
        // An apostrophe is written differently in each shell. This is the
        // Unix way; it is very rare in a URL or in a pattern.
        format!("'{}'", value.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(seed: &str) -> Config {
        Config::new(Url::parse(seed).unwrap())
    }

    fn command(cfg: &Config) -> String {
        Settings::new(cfg).command(&cfg.seed)
    }

    /// Site owners write this name in their robots.txt and look for it in
    /// their logs.
    #[test]
    fn it_says_who_it_is() {
        assert_eq!(ROBOTS_AGENT, "crawlroad");
        assert_eq!(
            default_user_agent(),
            concat!(
                "crawlroad/",
                env!("CARGO_PKG_VERSION"),
                " (+https://github.com/IvanChesa/crawlroad)"
            )
        );
    }

    #[test]
    fn command_only_names_what_was_changed() {
        let mut cfg = config("https://example.com");
        assert_eq!(
            command(&cfg),
            "crawlroad https://example.com/ --output report"
        );
        cfg.concurrency = 2;
        cfg.delay = Duration::from_millis(500);
        cfg.max_pages = 50;
        cfg.max_depth = Some(3);
        cfg.timeout = Duration::from_secs(5);
        cfg.user_agent = "My bot/1.0".into();
        cfg.respect_robots = false;
        cfg.use_sitemaps = false;
        cfg.check_external = true;
        cfg.include_subdomains = true;
        cfg.include = vec![Regex::new("/blog/").unwrap()];
        cfg.exclude = vec![Regex::new(r"\?sort=").unwrap(), Regex::new("it's").unwrap()];
        assert_eq!(
            command(&cfg),
            r"crawlroad https://example.com/ --concurrency 2 --delay 500 --max-pages 50 --max-depth 3 --timeout 5 --user-agent 'My bot/1.0' --ignore-robots --no-sitemap --check-external --include-subdomains --include /blog/ --exclude '\?sort=' --exclude 'it'\''s' --output report"
        );
        assert_eq!(
            command(&config("https://example.com/?a=1&b=2")),
            "crawlroad 'https://example.com/?a=1&b=2' --output report"
        );
    }

    #[test]
    fn credentials_are_never_saved() {
        let mut cfg = config("https://ana:s3cret@example.com/");
        cfg.user_agent = "bot (+https://ana:s3cret@example.com/bot)".into();
        cfg.include = vec![Regex::new(r"^https?://ana:s3cret@example\.com/blog").unwrap()];
        cfg.exclude = vec![Regex::new(r"https:\/\/ana:s3cret@example\.com").unwrap()];
        let settings = Settings::new(&cfg);
        assert!(settings.credentials);
        assert_eq!(settings.include, [r"^https?://example\.com/blog"]);
        assert_eq!(settings.exclude, [r"https:\/\/example\.com"]);
        let saved = format!(
            "{} {}",
            serde_json::to_string(&settings).unwrap(),
            command(&cfg)
        );
        assert!(
            !saved.contains("s3cret") && !saved.contains("ana"),
            "{saved}"
        );
    }

    #[test]
    fn credentials_are_only_sent_to_the_start_origin() {
        let cfg = config("https://ana:s3cret@example.com/");
        let sent = |url: &str| String::from(cfg.authorized(Url::parse(url).unwrap()));
        assert_eq!(
            sent("https://example.com/a"),
            "https://ana:s3cret@example.com/a"
        );
        for other in [
            "http://example.com/a",
            "https://example.com:8443/a",
            "https://blog.example.com/a",
        ] {
            assert_eq!(sent(other), other);
        }
    }
}
