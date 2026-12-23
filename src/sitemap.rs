//! XML sitemaps (and sitemap indexes, gzipped or not).

use std::collections::{HashSet, VecDeque};
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::GzDecoder;
use regex::Regex;
use reqwest::Client;
use url::Url;

use crate::config::Config;
use crate::model::SitemapFile;
use crate::urls::{self, Scope};

/// Sitemap files read in one crawl, at most.
const MAX_FILES: usize = 200;
/// Size limit for one (decompressed) sitemap file. The protocol says 50 MB.
const MAX_BYTES: u64 = 60 * 1024 * 1024;

// `<loc>` only: `<image:loc>`, `<video:player_loc>` and friends are not pages.
static LOC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<loc\s*>(.*?)</loc\s*>").expect("valid regex"));

#[derive(Debug, PartialEq)]
pub struct SitemapDoc {
    /// A sitemap index lists other sitemaps instead of pages.
    pub is_index: bool,
    pub locs: Vec<String>,
}

fn unescape(raw: &str) -> String {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix("<![CDATA[")
        .and_then(|rest| rest.strip_suffix("]]>"))
        .map(str::trim)
        .unwrap_or(raw);
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Parse the body of a sitemap. Accepts XML, gzipped XML and plain text
/// (one URL per line).
pub fn parse(bytes: &[u8]) -> SitemapDoc {
    let mut inflated = Vec::new();
    let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
        // Errors leave whatever was decoded so far, which is what we want.
        let _ = GzDecoder::new(bytes)
            .take(MAX_BYTES)
            .read_to_end(&mut inflated);
        &inflated[..]
    } else {
        bytes
    };
    let text = String::from_utf8_lossy(bytes);

    if !text.contains('<') {
        let locs = text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("http://") || line.starts_with("https://"))
            .map(String::from)
            .collect();
        return SitemapDoc {
            is_index: false,
            locs,
        };
    }

    SitemapDoc {
        is_index: text.contains("<sitemapindex"),
        locs: LOC
            .captures_iter(&text)
            .map(|caps| unescape(&caps[1]))
            .filter(|loc| !loc.is_empty())
            .collect(),
    }
}

/// Fetch `start` and every sitemap it points to.
///
/// Returns the files read and the distinct in-scope page URLs they list,
/// normalised, in order of appearance.
pub async fn collect(
    client: &Client,
    start: Vec<Url>,
    scope: &Scope,
    cfg: &Config,
) -> (Vec<SitemapFile>, Vec<String>) {
    let mut files = Vec::new();
    let mut pages = Vec::new();
    let mut seen_pages = HashSet::new();
    let mut seen_files: HashSet<String> = start.iter().map(|u| u.to_string()).collect();
    let mut queue: VecDeque<Url> = start.into();

    while let Some(url) = queue.pop_front() {
        if files.len() >= MAX_FILES {
            break;
        }
        let mut file = SitemapFile {
            url: url.to_string(),
            status: None,
            is_index: false,
            entries: 0,
            error: None,
        };
        match fetch(client, cfg.authorized(url)).await {
            Err(error) => file.error = Some(error),
            Ok((status, body)) => {
                file.status = Some(status);
                if status == 200 {
                    let doc = parse(&body);
                    file.is_index = doc.is_index;
                    file.entries = doc.locs.len();
                    for loc in doc.locs {
                        let Ok(loc) = Url::parse(&loc).map(urls::normalize) else {
                            continue;
                        };
                        if doc.is_index {
                            if seen_files.insert(loc.to_string()) {
                                queue.push_back(loc);
                            }
                        } else if scope.contains(&loc) && seen_pages.insert(loc.to_string()) {
                            pages.push(loc.into());
                        }
                    }
                }
            }
        }
        files.push(file);
    }

    (files, pages)
}

async fn fetch(client: &Client, url: Url) -> Result<(u16, Vec<u8>), String> {
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|e| crate::crawler::describe_error(&e))?;
    let status = response.status().as_u16();
    let mut body = Vec::new();
    if status == 200 {
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| crate::crawler::describe_error(&e))?
        {
            body.extend_from_slice(&chunk);
            if body.len() as u64 > MAX_BYTES {
                break;
            }
        }
    }
    Ok((status, body))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    const URLSET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">
  <url>
    <loc>https://a.com/</loc>
    <image:image><image:loc>https://a.com/foto.jpg</image:loc></image:image>
  </url>
  <url><loc>
    https://a.com/buscar?q=1&amp;p=2
  </loc><lastmod>2026-01-01</lastmod></url>
  <url><loc><![CDATA[https://a.com/cdata]]></loc></url>
</urlset>"#;

    #[test]
    fn urlset() {
        let doc = parse(URLSET.as_bytes());
        assert!(!doc.is_index);
        assert_eq!(
            doc.locs,
            vec![
                "https://a.com/",
                "https://a.com/buscar?q=1&p=2",
                "https://a.com/cdata"
            ]
        );
    }

    #[test]
    fn index() {
        let xml = "<sitemapindex><sitemap><loc>https://a.com/s1.xml</loc></sitemap>\
                   <sitemap><loc>https://a.com/s2.xml.gz</loc></sitemap></sitemapindex>";
        let doc = parse(xml.as_bytes());
        assert!(doc.is_index);
        assert_eq!(doc.locs.len(), 2);
    }

    #[test]
    fn gzip() {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(URLSET.as_bytes()).unwrap();
        let doc = parse(&encoder.finish().unwrap());
        assert_eq!(doc.locs.len(), 3);
    }

    #[test]
    fn plain_text() {
        let doc = parse(b"https://a.com/\n\n  https://a.com/b  \nnot a url\n");
        assert_eq!(doc.locs, vec!["https://a.com/", "https://a.com/b"]);
    }
}
