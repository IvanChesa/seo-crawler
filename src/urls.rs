//! URL normalisation and scope.

use url::Url;

/// Canonical form used to tell whether two URLs are the same resource:
/// no fragment, no empty query. Scheme and host are already lowercased by
/// the `url` crate, and default ports are dropped.
pub fn normalize(mut url: Url) -> Url {
    url.set_fragment(None);
    if url.query() == Some("") {
        url.set_query(None);
    }
    url
}

/// Resolve an `href`/`src` attribute against the page's base URL.
///
/// Returns `None` for anything that is not a web address: `mailto:`,
/// `tel:`, `javascript:`, `data:`, pure `#fragment` links and empty values.
pub fn resolve(base: &Url, href: &str) -> Option<Url> {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    let url = base.join(href).ok()?;
    match url.scheme() {
        "http" | "https" => Some(normalize(url)),
        _ => None,
    }
}

fn strip_www(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

/// Decides which URLs belong to the site being crawled.
///
/// `example.com` and `www.example.com` are the same site. Other subdomains
/// are external unless `include_subdomains` is set.
#[derive(Debug, Clone)]
pub struct Scope {
    host: String,
    include_subdomains: bool,
}

impl Scope {
    pub fn new(seed: &Url, include_subdomains: bool) -> Self {
        Self {
            host: strip_www(seed.host_str().unwrap_or_default()).to_string(),
            include_subdomains,
        }
    }

    pub fn contains(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else {
            return false;
        };
        let host = strip_www(host);
        if host == self.host {
            return true;
        }
        self.include_subdomains
            && host
                .strip_suffix(self.host.as_str())
                .is_some_and(|rest| rest.ends_with('.'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn normalize_drops_fragment_and_empty_query() {
        assert_eq!(
            normalize(u("https://a.com/x?#top")).as_str(),
            "https://a.com/x"
        );
        assert_eq!(
            normalize(u("https://A.com:443/x?b=1#c")).as_str(),
            "https://a.com/x?b=1"
        );
        assert_eq!(normalize(u("http://a.com")).as_str(), "http://a.com/");
    }

    #[test]
    fn resolve_handles_relative_and_rejects_non_web() {
        let base = u("https://a.com/dir/page.html");
        assert_eq!(
            resolve(&base, "other").unwrap().as_str(),
            "https://a.com/dir/other"
        );
        assert_eq!(
            resolve(&base, "/root#x").unwrap().as_str(),
            "https://a.com/root"
        );
        assert_eq!(
            resolve(&base, "//b.com/z").unwrap().as_str(),
            "https://b.com/z"
        );
        assert_eq!(
            resolve(&base, " ../up ").unwrap().as_str(),
            "https://a.com/up"
        );
        for bad in [
            "",
            "#top",
            "mailto:a@b.c",
            "tel:+34600",
            "javascript:void(0)",
            "data:image/png;base64,AA",
        ] {
            assert!(resolve(&base, bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn scope_treats_www_as_same_site() {
        let scope = Scope::new(&u("https://www.example.com/"), false);
        assert!(scope.contains(&u("https://example.com/a")));
        assert!(scope.contains(&u("http://www.example.com/a")));
        assert!(!scope.contains(&u("https://blog.example.com/")));
        assert!(!scope.contains(&u("https://notexample.com/")));
    }

    #[test]
    fn scope_can_include_subdomains() {
        let scope = Scope::new(&u("https://example.com/"), true);
        assert!(scope.contains(&u("https://blog.example.com/")));
        assert!(!scope.contains(&u("https://badexample.com/")));
    }
}
