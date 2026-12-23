//! End-to-end: crawl a small site served from this process.

use std::collections::HashMap;
use std::future::pending;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use seo_crawler::checks::{self, Issue};
use seo_crawler::config::Config;
use seo_crawler::crawler::crawl;
use seo_crawler::model::{CrawlResult, Page};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

enum Reply {
    Body(&'static str, String),
    Redirect(u16, &'static str),
}

struct Site {
    addr: SocketAddr,
    /// Paths requested, in order.
    hits: Arc<Mutex<Vec<String>>>,
}

impl Site {
    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    fn hits(&self, path: &str) -> usize {
        self.hits
            .lock()
            .unwrap()
            .iter()
            .filter(|p| *p == path)
            .count()
    }
}

/// Serve `routes` (built from the listening address) on a free local port.
/// Unknown paths answer 404.
async fn serve(routes: impl FnOnce(SocketAddr) -> HashMap<&'static str, Reply>) -> Site {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let routes = Arc::new(routes(addr));
    let hits = Arc::new(Mutex::new(Vec::new()));

    let log = hits.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let routes = routes.clone();
            let log = log.clone();
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut chunk = [0u8; 2048];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
                        _ => return,
                    }
                }
                let request = String::from_utf8_lossy(&request);
                let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
                log.lock().unwrap().push(path.clone());

                let response = match routes.get(path.as_str()) {
                    Some(Reply::Body(content_type, body)) => format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    Some(Reply::Redirect(status, location)) => format!(
                        "HTTP/1.1 {status} Moved\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    ),
                    None => "HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found".to_string(),
                };
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });

    Site { addr, hits }
}

/// A page with nothing to complain about, plus `extra_head` and `body`.
fn html(title: &str, extra_head: &str, body: &str) -> Reply {
    Reply::Body(
        "text/html; charset=utf-8",
        format!(
            r#"<!doctype html><html lang="en"><head>
<title>{title}</title>
<meta name="description" content="A description written for the page called {title}, long enough to pass the checks.">
<meta name="viewport" content="width=device-width, initial-scale=1">
{extra_head}
</head><body><h1>{title}</h1>{body}</body></html>"#
        ),
    )
}

async fn demo_site() -> Site {
    serve(|addr| {
        HashMap::from([
            (
                "/",
                html(
                    "Home page of the demo site",
                    "",
                    r##"<a href="/a">A</a> <a href="/a#again">A again</a> <a href="/b">B</a>
                        <a href="/c">C</a> <a href="/old">Old</a> <a href="/missing">Missing</a>
                        <a href="/private/x">Private</a> <a href="#top">Top</a>
                        <a href="mailto:me@example.com">Mail</a>
                        <a href="http://localhost:9/external">External</a>
                        <img src="/img.png">"##,
                ),
            ),
            ("/a", html("One title shared by two pages", "", r#"<p>Page A.</p><a href="/">Home</a>"#)),
            ("/c", html("One title shared by two pages", "", "<p>Page C.</p>")),
            (
                "/b",
                html("A page that should not be indexed", r#"<meta name="robots" content="noindex">"#, "<p>Page B.</p>"),
            ),
            ("/old", Reply::Redirect(301, "/mid")),
            ("/mid", Reply::Redirect(302, "/a")),
            ("/img.png", Reply::Body("image/png", "not really a png".into())),
            (
                "/orphan",
                html("A page nobody links to at all", "", r#"<a href="/hidden">Hidden</a>"#),
            ),
            ("/hidden", html("Reachable only from the orphan", "", "")),
            ("/private/x", html("Must never be requested", "", "")),
            (
                "/robots.txt",
                Reply::Body(
                    "text/plain",
                    format!("User-agent: *\nDisallow: /private/\n\nSitemap: http://{addr}/sitemap.xml\n"),
                ),
            ),
            (
                "/sitemap.xml",
                Reply::Body(
                    "application/xml",
                    format!(
                        "<urlset><url><loc>http://{addr}/</loc></url><url><loc>http://{addr}/a</loc></url>\
                         <url><loc>http://{addr}/b</loc></url><url><loc>http://{addr}/c</loc></url>\
                         <url><loc>http://{addr}/orphan</loc></url></urlset>"
                    ),
                ),
            ),
        ])
    })
    .await
}

async fn run(site: &Site, configure: impl FnOnce(&mut Config)) -> (CrawlResult, Vec<Issue>) {
    let mut cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    configure(&mut cfg);
    let result = crawl(cfg, pending(), |_| {}).await.unwrap();
    let issues = checks::analyze(&result);
    (result, issues)
}

fn page<'a>(result: &'a CrawlResult, url: &str) -> &'a Page {
    result
        .pages
        .iter()
        .find(|p| p.url == url)
        .unwrap_or_else(|| panic!("{url} was not crawled"))
}

fn has(issues: &[Issue], code: &str, url: &str) -> bool {
    issues.iter().any(|i| i.code == code && i.url == url)
}

#[tokio::test]
async fn crawls_the_whole_site_and_finds_its_problems() {
    let site = demo_site().await;
    let (result, issues) = run(&site, |_| {}).await;

    // What was fetched, and how.
    assert_eq!(page(&result, &site.url("/")).depth, Some(0));
    assert_eq!(page(&result, &site.url("/")).status, Some(200));
    assert_eq!(page(&result, &site.url("/a")).depth, Some(1));
    assert_eq!(page(&result, &site.url("/missing")).status, Some(404));
    let old = page(&result, &site.url("/old"));
    assert_eq!(old.status, Some(301));
    assert_eq!(old.redirect_to.as_deref(), Some(site.url("/mid").as_str()));
    assert_eq!(page(&result, &site.url("/mid")).status, Some(302));
    let image = page(&result, &site.url("/img.png"));
    assert_eq!(image.status, Some(200));
    assert!(image.html.is_none());

    // robots.txt is obeyed: recorded, never requested.
    assert!(page(&result, &site.url("/private/x")).blocked_by_robots);
    assert_eq!(site.hits("/private/x"), 0);

    // The sitemap adds the page nobody links to, without following it.
    assert_eq!(result.sitemap_urls, 5);
    let orphan = page(&result, &site.url("/orphan"));
    assert_eq!(orphan.depth, None);
    assert!(orphan.in_sitemap);
    assert_eq!(site.hits("/hidden"), 0);

    // Every URL is requested exactly once, and external links are left alone.
    for path in [
        "/", "/a", "/b", "/c", "/old", "/mid", "/missing", "/img.png", "/orphan",
    ] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
    assert_eq!(result.pages.len(), 10);
    assert!(result.pages.iter().all(|p| p.internal));
    assert!(!result.truncated && !result.interrupted);

    // Link bookkeeping on the home page: /a twice counts once.
    let home = page(&result, &site.url("/")).html.as_ref().unwrap();
    assert_eq!(home.internal_links, 6);
    assert_eq!(home.external_links, 1);

    // The problems.
    assert!(has(&issues, "broken-page", &site.url("/missing")));
    assert!(has(&issues, "redirect-chain", &site.url("/old")));
    assert!(has(&issues, "internal-redirect-link", &site.url("/old")));
    assert!(has(&issues, "duplicate-title", &site.url("/a")));
    assert!(has(&issues, "duplicate-title", &site.url("/c")));
    assert!(has(&issues, "noindex-in-sitemap", &site.url("/b")));
    assert!(has(&issues, "orphan-page", &site.url("/orphan")));
    assert!(has(&issues, "blocked-by-robots", &site.url("/private/x")));
    assert!(has(&issues, "image-missing-alt", &site.url("/")));
    assert!(!has(&issues, "orphan-page", &site.url("/a")));
    assert!(
        !issues
            .iter()
            .any(|i| i.code == "no-sitemap" || i.code == "no-robots-txt")
    );
}

#[tokio::test]
async fn redirect_loops_linked_from_a_page_are_found() {
    let site = serve(|_| {
        HashMap::from([
            (
                "/",
                html(
                    "Links straight into redirect loops",
                    "",
                    r#"<a href="/y">Loop of two</a> <a href="/self">Loop of one</a>
                        <a href="/old">Chain</a>"#,
                ),
            ),
            ("/x", Reply::Redirect(301, "/y")),
            ("/y", Reply::Redirect(301, "/x")),
            // The fragment is not part of what the server is asked for.
            ("/self", Reply::Redirect(302, "/self#again")),
            ("/old", Reply::Redirect(301, "/mid")),
            ("/mid", Reply::Redirect(301, "/")),
        ])
    })
    .await;
    let (_, issues) = run(&site, |_| {}).await;

    let found = |code: &str| -> Vec<(String, String)> {
        issues
            .iter()
            .filter(|i| i.code == code)
            .map(|i| (i.url.clone(), i.detail.clone()))
            .collect()
    };
    let (x, y, own) = (site.url("/x"), site.url("/y"), site.url("/self"));
    assert_eq!(
        found("redirect-loop"),
        vec![
            (own.clone(), format!("{own} -> {own}")),
            (x.clone(), format!("{x} -> {y} -> {x}")),
        ]
    );
    let (old, mid, home) = (site.url("/old"), site.url("/mid"), site.url("/"));
    assert_eq!(
        found("redirect-chain"),
        vec![(old.clone(), format!("2 hops: {old} -> {mid} -> {home}"))]
    );
    for path in ["/x", "/y", "/self"] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
}

#[tokio::test]
async fn limits_are_respected() {
    let site = demo_site().await;

    // Depth 0: the start page only, and no orphan pass (it would mislabel
    // every page the depth limit kept us from).
    let (result, issues) = run(&site, |cfg| cfg.max_depth = Some(0)).await;
    assert_eq!(result.pages.len(), 1);
    assert!(!issues.iter().any(|i| i.code == "orphan-page"));

    let (result, _) = run(&site, |cfg| cfg.max_pages = 3).await;
    assert_eq!(
        result.pages.iter().filter(|p| !p.blocked_by_robots).count(),
        3
    );
    assert!(result.truncated);

    let (result, _) = run(&site, |cfg| {
        cfg.exclude = vec![regex::Regex::new("/(old|missing)$").unwrap()];
    })
    .await;
    assert!(
        result
            .pages
            .iter()
            .all(|p| !p.url.ends_with("/old") && !p.url.ends_with("/missing"))
    );
}

#[tokio::test]
async fn robots_can_be_ignored_and_sitemaps_skipped() {
    let site = demo_site().await;
    let (result, issues) = run(&site, |cfg| {
        cfg.respect_robots = false;
        cfg.use_sitemaps = false;
    })
    .await;
    assert_eq!(page(&result, &site.url("/private/x")).status, Some(200));
    assert_eq!(site.hits("/robots.txt"), 0);
    assert_eq!(site.hits("/sitemap.xml"), 0);
    assert!(result.pages.iter().all(|p| !p.url.ends_with("/orphan")));
    assert!(!issues.iter().any(|i| i.code == "not-in-sitemap"));
}

#[tokio::test]
async fn external_links_are_checked_on_request() {
    // "localhost" and "127.0.0.1" are different hosts to the crawler, so
    // the second server plays the part of another website.
    let other = serve(|_| HashMap::from([("/fine", html("Somebody else's page", "", ""))])).await;
    let fine = format!("http://localhost:{}/fine", other.addr.port());
    let gone = format!("http://localhost:{}/gone", other.addr.port());
    let body = format!(r#"<a href="{fine}">Fine</a> <a href="{gone}">Gone</a>"#);
    let site = serve(move |_| {
        HashMap::from([
            ("/", html("A page with two external links", "", &body)),
            ("/robots.txt", Reply::Body("text/plain", String::new())),
        ])
    })
    .await;

    let (result, issues) = run(&site, |_| {}).await;
    assert_eq!(result.pages.len(), 1);
    assert_eq!(other.hits("/gone"), 0);

    let (result, issues_checked) = run(&site, |cfg| cfg.check_external = true).await;
    assert_eq!(page(&result, &fine).status, Some(200));
    assert!(!page(&result, &fine).internal);
    assert!(
        page(&result, &fine).html.is_none(),
        "external pages are not parsed"
    );
    assert_eq!(page(&result, &gone).status, Some(404));
    assert!(has(&issues_checked, "broken-external-link", &gone));
    assert!(!has(&issues, "broken-external-link", &gone));
    // No sitemap here: said once, against the start URL.
    assert!(has(&issues_checked, "no-sitemap", &site.url("/")));
}
