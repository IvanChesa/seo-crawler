//! The crawl itself: a breadth-first walk of the site with a fixed number
//! of requests in flight.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderValue, LOCATION};
use reqwest::{Client, redirect};
use tokio::task::JoinSet;
use tokio::time::Instant;
use url::Url;

use crate::config::{Config, Settings};
use crate::model::{CrawlResult, Edge, LinkKind, Page, RobotsInfo};
use crate::robots::Robots;
use crate::urls::{self, Scope};
use crate::{parse, sitemap};

/// robots.txt is cut at this size, like Google does.
const MAX_ROBOTS_BYTES: usize = 500 * 1024;

/// A URL waiting to be requested.
#[derive(Debug, Clone)]
struct Task {
    url: Url,
    /// Clicks from the seed; `None` for sitemap-only and external URLs.
    depth: Option<u32>,
    internal: bool,
    /// Whether links found on this page are added to the queue.
    follow: bool,
}

/// Reported after every URL is processed.
pub struct Progress<'a> {
    pub done: usize,
    pub queued: usize,
    pub page: &'a Page,
}

#[derive(Default)]
struct Frontier {
    seen: HashSet<String>,
    queue: VecDeque<Task>,
}

impl Frontier {
    fn push(&mut self, task: Task) {
        if self.seen.insert(task.url.to_string()) {
            self.queue.push_back(task);
        }
    }

    /// Decide what to do with a URL found on `parent`.
    fn discover(
        &mut self,
        url: Url,
        parent: &Task,
        via_redirect: bool,
        cfg: &Config,
        scope: &Scope,
    ) {
        if self.seen.contains(url.as_str()) {
            return;
        }
        if !scope.contains(&url) {
            if cfg.check_external {
                self.push(Task {
                    url,
                    depth: None,
                    internal: false,
                    follow: false,
                });
            }
            return;
        }
        if via_redirect {
            // Always resolve redirects, so chains are complete.
            self.push(Task {
                url,
                depth: parent.depth,
                internal: true,
                follow: parent.follow,
            });
            return;
        }
        if !parent.follow {
            return;
        }
        let depth = parent.depth.map(|d| d + 1);
        if let (Some(max), Some(depth)) = (cfg.max_depth, depth)
            && depth > max
        {
            return;
        }
        if !cfg.passes_filters(url.as_str()) {
            return;
        }
        self.push(Task {
            url,
            depth,
            internal: true,
            follow: true,
        });
    }
}

/// Spaces out requests to the same host.
#[derive(Default)]
struct Throttle {
    next_slot: Mutex<HashMap<String, Instant>>,
}

impl Throttle {
    async fn wait(&self, host: &str, delay: Duration) {
        if delay.is_zero() {
            return;
        }
        let slot = {
            let mut next_slot = self.next_slot.lock().expect("throttle lock");
            let now = Instant::now();
            let slot = next_slot
                .get(host)
                .copied()
                .filter(|t| *t > now)
                .unwrap_or(now);
            next_slot.insert(host.to_string(), slot + delay);
            slot
        };
        tokio::time::sleep_until(slot).await;
    }
}

/// A short, readable reason for a failed request.
pub fn describe_error(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "timed out".into();
    }
    // The innermost cause is the informative one (DNS, TLS, refused...).
    let mut cause: &dyn std::error::Error = error;
    while let Some(next) = cause.source() {
        cause = next;
    }
    let kind = if error.is_connect() {
        "connection failed"
    } else if error.is_redirect() {
        "redirect failed"
    } else if error.is_body() || error.is_decode() {
        "bad response body"
    } else {
        "request failed"
    };
    let text = format!("{kind}: {cause}");
    match text.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

fn build_client(cfg: &Config, policy: redirect::Policy) -> Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    );
    Client::builder()
        .user_agent(&cfg.user_agent)
        .default_headers(headers)
        .redirect(policy)
        .timeout(cfg.timeout)
        .connect_timeout(cfg.timeout.min(Duration::from_secs(10)))
        .build()
        .context("could not set up the HTTP client")
}

fn robots_url(url: &Url) -> Url {
    let mut robots = url.clone();
    robots.set_path("/robots.txt");
    robots.set_query(None);
    robots.set_fragment(None);
    robots
}

async fn fetch_robots(client: &Client, url: &Url, cfg: &Config) -> Robots {
    let request = client.get(cfg.authorized(robots_url(url)));
    let Ok(response) = request.send().await else {
        return Robots::allow_all(None);
    };
    let status = response.status().as_u16();
    let body = response.bytes().await.unwrap_or_default();
    Robots::from_response(status, &body[..body.len().min(MAX_ROBOTS_BYTES)])
}

fn is_html(content_type: &str) -> bool {
    let mime = content_type.split(';').next().unwrap_or_default().trim();
    mime.eq_ignore_ascii_case("text/html") || mime.eq_ignore_ascii_case("application/xhtml+xml")
}

async fn fetch_page(client: &Client, task: &Task, cfg: &Config) -> Page {
    let mut page = Page {
        url: task.url.to_string(),
        internal: task.internal,
        depth: task.depth,
        ..Page::default()
    };

    let started = Instant::now();
    let mut response = match client.get(cfg.authorized(task.url.clone())).send().await {
        Ok(response) => response,
        Err(error) => {
            page.error = Some(describe_error(&error));
            return page;
        }
    };
    page.response_ms = Some(started.elapsed().as_millis() as u64);

    let status = response.status();
    page.status = Some(status.as_u16());
    page.size_bytes = response.content_length();
    {
        let headers = response.headers();
        page.content_type = headers
            .get(CONTENT_TYPE)
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned());
        let x_robots: Vec<_> = headers
            .get_all("x-robots-tag")
            .iter()
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .collect();
        if !x_robots.is_empty() {
            page.x_robots_tag = Some(x_robots.join(", "));
        }
        if status.is_redirection() {
            page.redirect_to = headers
                .get(LOCATION)
                .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
                .and_then(|location| task.url.join(location.trim()).ok())
                .filter(|target| matches!(target.scheme(), "http" | "https"))
                .map(|target| urls::normalize(target).into());
            return page;
        }
    }

    // Only the HTML of the site itself is read; for everything else the
    // status line is all we need.
    let html = page.content_type.as_deref().is_some_and(is_html);
    if !(task.internal && status.as_u16() == 200 && html) {
        return page;
    }

    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                let room = cfg.max_body_bytes - body.len();
                if chunk.len() >= room {
                    body.extend_from_slice(&chunk[..room]);
                    break;
                }
                body.extend_from_slice(&chunk);
            }
            Ok(None) => break,
            Err(error) => {
                page.error = Some(describe_error(&error));
                break;
            }
        }
    }
    page.size_bytes = Some(body.len() as u64);

    let content_type = page.content_type.clone();
    let url = task.url.clone();
    page.html = tokio::task::spawn_blocking(move || {
        let text = parse::decode(&body, content_type.as_deref());
        parse::parse(&text, &url)
    })
    .await
    .ok();
    page
}

/// Click depth is only exact once the whole link graph is known: with
/// several requests in flight, a page can be reached through a long path
/// before the short one has been seen.
fn recompute_depths(seed: &str, pages: &mut [Page], edges: &[Edge]) {
    let mut out: HashMap<&str, Vec<(&str, u32)>> = HashMap::new();
    for edge in edges.iter().filter(|e| e.internal) {
        out.entry(&edge.from).or_default().push((&edge.to, 1));
    }
    let redirects: Vec<(String, String)> = pages
        .iter()
        .filter_map(|p| Some((p.url.clone(), p.redirect_to.clone()?)))
        .collect();
    for (from, to) in &redirects {
        out.entry(from).or_default().push((to, 0));
    }

    // 0-1 breadth-first search: following a redirect costs no click.
    let mut depth: HashMap<&str, u32> = HashMap::from([(seed, 0)]);
    let mut queue = VecDeque::from([(seed, 0u32)]);
    while let Some((url, d)) = queue.pop_front() {
        if depth.get(url).is_some_and(|best| *best < d) {
            continue;
        }
        for &(next, cost) in out.get(url).map(Vec::as_slice).unwrap_or_default() {
            let candidate = d + cost;
            if depth.get(next).is_none_or(|best| candidate < *best) {
                depth.insert(next, candidate);
                if cost == 0 {
                    queue.push_front((next, candidate));
                } else {
                    queue.push_back((next, candidate));
                }
            }
        }
    }

    let depth: HashMap<String, u32> = depth.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    for page in pages.iter_mut().filter(|p| p.depth.is_some()) {
        if let Some(d) = depth.get(&page.url) {
            page.depth = Some(*d);
        }
    }
}

/// Crawl the site described by `cfg`.
///
/// `stop` ends the crawl early when it completes (the CLI passes Ctrl-C);
/// what was gathered until then is returned. `on_progress` is called after
/// each URL.
pub async fn crawl<S, P>(cfg: Config, stop: S, mut on_progress: P) -> Result<CrawlResult>
where
    S: Future<Output = ()>,
    P: FnMut(Progress<'_>),
{
    let started = Instant::now();
    let started_at = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    let cfg = Arc::new(cfg);
    let client = build_client(&cfg, redirect::Policy::none())?;
    // robots.txt and sitemaps are fetched following redirects.
    let aux_client = build_client(&cfg, redirect::Policy::limited(5))?;
    let scope = Scope::new(&cfg.seed, cfg.include_subdomains);
    let seed = urls::normalize(cfg.seed.clone());
    let throttle = Arc::new(Throttle::default());

    // robots.txt, one per origin, fetched the first time the origin is seen.
    let mut robots_cache: HashMap<String, Arc<Robots>> = HashMap::new();
    let mut robots_info = None;
    let mut sitemap_files = Vec::new();
    let mut sitemap_pages = Vec::new();

    if cfg.respect_robots || cfg.use_sitemaps {
        let robots = Arc::new(fetch_robots(&aux_client, &seed, &cfg).await);
        robots_info = Some(RobotsInfo {
            url: robots_url(&seed).into(),
            status: robots.status,
            crawl_delay_secs: robots.crawl_delay.map(|d| d.as_secs_f32()),
        });
        if cfg.use_sitemaps {
            let mut start: Vec<Url> = robots
                .sitemaps
                .iter()
                .filter_map(|s| Url::parse(s.trim()).ok().map(urls::normalize))
                .collect();
            if start.is_empty()
                && let Ok(default) = seed.join("/sitemap.xml")
            {
                start.push(default);
            }
            (sitemap_files, sitemap_pages) =
                sitemap::collect(&aux_client, start, &scope, &cfg).await;
        }
        robots_cache.insert(seed.origin().ascii_serialization(), robots);
    }
    let in_sitemap: HashSet<&str> = sitemap_pages.iter().map(String::as_str).collect();

    let mut frontier = Frontier::default();
    frontier.push(Task {
        url: seed.clone(),
        depth: Some(0),
        internal: true,
        follow: true,
    });

    let mut running: JoinSet<(Task, Page)> = JoinSet::new();
    let mut pages: Vec<Page> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut internal_requested = 0usize;
    let mut truncated = false;
    let mut interrupted = false;
    let mut sitemap_pass_done = false;
    tokio::pin!(stop);

    loop {
        // Fill the free slots.
        while running.len() < cfg.concurrency.max(1) {
            let Some(task) = frontier.queue.pop_front() else {
                break;
            };
            let mut delay = cfg.delay;
            if task.internal {
                if internal_requested >= cfg.max_pages {
                    truncated = true;
                    continue;
                }
                if cfg.respect_robots {
                    let origin = task.url.origin().ascii_serialization();
                    let robots = match robots_cache.get(&origin) {
                        Some(robots) => robots.clone(),
                        None => {
                            let robots = Arc::new(fetch_robots(&aux_client, &task.url, &cfg).await);
                            robots_cache.insert(origin, robots.clone());
                            robots
                        }
                    };
                    if !robots.allowed(task.url.as_str()) {
                        let page = Page {
                            url: task.url.to_string(),
                            internal: true,
                            depth: task.depth,
                            blocked_by_robots: true,
                            in_sitemap: in_sitemap.contains(task.url.as_str()),
                            ..Page::default()
                        };
                        on_progress(Progress {
                            done: pages.len() + 1,
                            queued: frontier.queue.len() + running.len(),
                            page: &page,
                        });
                        pages.push(page);
                        continue;
                    }
                    if let Some(crawl_delay) = robots.crawl_delay {
                        delay = delay.max(crawl_delay);
                    }
                }
                internal_requested += 1;
            }
            let client = client.clone();
            let cfg = cfg.clone();
            let throttle = throttle.clone();
            running.spawn(async move {
                throttle
                    .wait(task.url.host_str().unwrap_or_default(), delay)
                    .await;
                let page = fetch_page(&client, &task, &cfg).await;
                (task, page)
            });
        }

        if running.is_empty() {
            // Nothing left to follow. Last pass: URLs that are listed in the
            // sitemap but that no page links to. Only meaningful when the
            // crawl was allowed to reach the whole site.
            if !sitemap_pass_done && !truncated && cfg.covers_whole_site() {
                sitemap_pass_done = true;
                for url in &sitemap_pages {
                    if let Ok(url) = Url::parse(url) {
                        frontier.push(Task {
                            url,
                            depth: None,
                            internal: true,
                            follow: false,
                        });
                    }
                }
                if !frontier.queue.is_empty() {
                    continue;
                }
            }
            break;
        }

        let (task, mut page) = tokio::select! {
            _ = &mut stop => {
                interrupted = true;
                running.abort_all();
                break;
            }
            joined = running.join_next() => match joined {
                Some(Ok(done)) => done,
                _ => continue,
            },
        };

        page.in_sitemap = in_sitemap.contains(page.url.as_str());

        if let Some(target) = page.redirect_to.as_deref().and_then(|t| Url::parse(t).ok()) {
            frontier.discover(target, &task, true, &cfg, &scope);
        }

        if let Some(html) = page.html.as_mut() {
            let mut on_page = HashSet::new();
            for link in std::mem::take(&mut html.links) {
                if !on_page.insert((link.url.clone(), link.kind)) {
                    continue;
                }
                let Ok(target) = Url::parse(&link.url) else {
                    continue;
                };
                let internal = scope.contains(&target);
                if link.kind == LinkKind::Anchor {
                    if internal {
                        html.internal_links += 1;
                    } else {
                        html.external_links += 1;
                    }
                }
                edges.push(Edge {
                    from: page.url.clone(),
                    to: link.url,
                    kind: link.kind,
                    text: link.text,
                    nofollow: link.nofollow,
                    internal,
                });
                frontier.discover(target, &task, false, &cfg, &scope);
            }
        }

        on_progress(Progress {
            done: pages.len() + 1,
            queued: frontier.queue.len() + running.len(),
            page: &page,
        });
        pages.push(page);
    }

    recompute_depths(seed.as_str(), &mut pages, &edges);

    let settings = Settings::new(&cfg);
    Ok(CrawlResult {
        command: settings.command(&seed),
        seed: seed.into(),
        started: started_at,
        settings,
        pages,
        edges,
        robots: robots_info,
        sitemaps: sitemap_files,
        sitemap_urls: sitemap_pages.len(),
        duration: started.elapsed(),
        truncated,
        interrupted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(url: &str, depth: u32, redirect_to: Option<&str>) -> Page {
        Page {
            url: url.into(),
            internal: true,
            depth: Some(depth),
            redirect_to: redirect_to.map(String::from),
            ..Page::default()
        }
    }

    fn edge(from: &str, to: &str) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind: LinkKind::Anchor,
            text: String::new(),
            nofollow: false,
            internal: true,
        }
    }

    #[test]
    fn depth_takes_the_shortest_path_and_redirects_are_free() {
        // seed -> a -> b -> c, but also seed -> old =301=> c
        let mut pages = vec![
            page("s", 0, None),
            page("a", 1, None),
            page("b", 2, None),
            page("c", 3, None),
            page("old", 1, Some("c")),
        ];
        let edges = vec![
            edge("s", "a"),
            edge("a", "b"),
            edge("b", "c"),
            edge("s", "old"),
        ];
        recompute_depths("s", &mut pages, &edges);
        let depth = |url: &str| pages.iter().find(|p| p.url == url).unwrap().depth;
        assert_eq!(depth("b"), Some(2));
        assert_eq!(depth("old"), Some(1));
        assert_eq!(depth("c"), Some(1));
    }

    #[test]
    fn html_content_types() {
        assert!(is_html("text/html"));
        assert!(is_html("Text/HTML; charset=utf-8"));
        assert!(is_html("application/xhtml+xml"));
        assert!(!is_html("application/pdf"));
        assert!(!is_html("image/png"));
    }
}
