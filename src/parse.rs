//! Reads the SEO-relevant parts of an HTML document.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use ego_tree::iter::Edge;
use encoding_rs::{Encoding, UTF_8};
use regex::bytes::Regex as BytesRegex;
use scraper::{ElementRef, Html, Node, Selector};
use url::Url;

use crate::model::{Hreflang, HtmlData, Link, LinkKind};
use crate::urls;

macro_rules! selector {
    ($name:ident, $css:literal) => {
        static $name: LazyLock<Selector> =
            LazyLock::new(|| Selector::parse($css).expect("valid selector"));
    };
}

selector!(BASE, "base[href]");
selector!(TITLE, "head > title");
selector!(DESCRIPTION, r#"meta[name="description" i]"#);
selector!(ROBOTS, r#"meta[name="robots" i]"#);
selector!(CANONICAL, r#"link[rel~="canonical" i][href]"#);
selector!(HREFLANG, r#"link[rel~="alternate" i][hreflang][href]"#);
selector!(VIEWPORT, r#"meta[name="viewport" i]"#);
selector!(OPEN_GRAPH, r#"meta[property^="og:" i]"#);
selector!(JSON_LD, r#"script[type="application/ld+json" i]"#);
selector!(HTML, "html");
selector!(BODY, "body");
selector!(H1, "h1");
selector!(H2, "h2");
selector!(ANCHOR, "a[href]");
selector!(IMG, "img");
selector!(
    SUBRESOURCE,
    r#"img[src], script[src], iframe[src], source[src], video[src], audio[src], link[rel~="stylesheet" i][href]"#
);

static META_CHARSET: LazyLock<BytesRegex> = LazyLock::new(|| {
    BytesRegex::new(r#"(?i)<meta[^>]+charset\s*=\s*["']?\s*([a-z0-9_\-:.]+)"#).expect("valid regex")
});

/// Turn the response body into text, honouring the charset declared in the
/// `Content-Type` header or, failing that, in a `<meta>` tag. A byte-order
/// mark wins over both. Defaults to UTF-8.
pub fn decode(bytes: &[u8], content_type: Option<&str>) -> String {
    let from_header = content_type.and_then(|ct| {
        ct.split(';')
            .filter_map(|part| part.trim().split_once('='))
            .find(|(key, _)| key.trim().eq_ignore_ascii_case("charset"))
            .map(|(_, value)| value.trim().trim_matches(['"', '\'']).as_bytes().to_vec())
    });
    let label = from_header.or_else(|| {
        let head = &bytes[..bytes.len().min(4096)];
        META_CHARSET.captures(head).map(|caps| caps[1].to_vec())
    });
    let encoding = label
        .and_then(|label| Encoding::for_label(&label))
        .unwrap_or(UTF_8);
    encoding.decode(bytes).0.into_owned()
}

/// Collapse runs of whitespace and trim.
fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of(el: ElementRef) -> String {
    clean(&el.text().collect::<String>())
}

fn non_empty(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

fn is_hidden(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "noscript" | "template" | "svg")
}

/// Text a visitor can read: everything in `<body>` except scripts, styles
/// and the like.
fn visible_text(body: ElementRef) -> String {
    let mut out = String::new();
    let mut hidden_depth = 0usize;
    for edge in body.traverse() {
        match edge {
            Edge::Open(node) => match node.value() {
                Node::Element(el) if is_hidden(el.name()) => hidden_depth += 1,
                Node::Text(text) if hidden_depth == 0 => {
                    out.push_str(text);
                    out.push(' ');
                }
                _ => {}
            },
            Edge::Close(node) => {
                if let Node::Element(el) = node.value()
                    && is_hidden(el.name())
                {
                    hidden_depth -= 1;
                }
            }
        }
    }
    clean(&out)
}

/// Parse `html`, fetched from `page_url`.
pub fn parse(html: &str, page_url: &Url) -> HtmlData {
    let doc = Html::parse_document(html);
    let mut data = HtmlData::default();

    // Relative URLs resolve against <base href> when there is one.
    let base = doc
        .select(&BASE)
        .next()
        .and_then(|el| el.value().attr("href"))
        .and_then(|href| page_url.join(href.trim()).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or_else(|| page_url.clone());

    let titles: Vec<String> = doc.select(&TITLE).map(text_of).collect();
    data.title_count = titles.len();
    data.title = titles.into_iter().find(|t| !t.is_empty());

    let descriptions: Vec<String> = doc
        .select(&DESCRIPTION)
        .map(|el| clean(el.value().attr("content").unwrap_or_default()))
        .collect();
    data.description_count = descriptions.len();
    data.description = descriptions.into_iter().find(|d| !d.is_empty());

    let robots: Vec<String> = doc
        .select(&ROBOTS)
        .filter_map(|el| el.value().attr("content"))
        .map(clean)
        .filter(|c| !c.is_empty())
        .collect();
    data.meta_robots = non_empty(robots.join(", "));

    let canonicals: Vec<String> = doc
        .select(&CANONICAL)
        .filter_map(|el| el.value().attr("href"))
        .filter_map(|href| urls::resolve(&base, href))
        .map(String::from)
        .collect();
    data.canonical_count = canonicals.len();
    data.canonical = canonicals.into_iter().next();

    data.hreflang = doc
        .select(&HREFLANG)
        .filter_map(|el| {
            let lang = el.value().attr("hreflang")?.trim().to_string();
            let href = urls::resolve(&base, el.value().attr("href")?)?;
            Some(Hreflang {
                lang,
                href: href.into(),
            })
        })
        .collect();

    data.lang = doc
        .select(&HTML)
        .next()
        .and_then(|el| el.value().attr("lang"))
        .map(|lang| lang.trim().to_string())
        .filter(|lang| !lang.is_empty());
    data.has_viewport = doc.select(&VIEWPORT).next().is_some();
    data.has_open_graph = doc.select(&OPEN_GRAPH).next().is_some();
    data.json_ld_count = doc.select(&JSON_LD).count();

    data.h1 = doc
        .select(&H1)
        .map(text_of)
        .filter(|t| !t.is_empty())
        .collect();
    data.h2_count = doc.select(&H2).count();

    let text = doc
        .select(&BODY)
        .next()
        .map(visible_text)
        .unwrap_or_default();
    data.word_count = text.split_whitespace().count();
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    data.content_hash = format!("{:016x}", hasher.finish());

    for a in doc.select(&ANCHOR) {
        let el = a.value();
        let Some(url) = el.attr("href").and_then(|href| urls::resolve(&base, href)) else {
            continue;
        };
        let mut text = text_of(a);
        if text.is_empty() {
            // Image links: the alt text plays the role of the anchor text.
            text = a
                .select(&IMG)
                .find_map(|img| img.value().attr("alt"))
                .map(clean)
                .unwrap_or_default();
        }
        let nofollow = el.attr("rel").is_some_and(|rel| {
            rel.split_whitespace()
                .any(|r| r.eq_ignore_ascii_case("nofollow"))
        });
        data.links.push(Link {
            url: url.into(),
            kind: LinkKind::Anchor,
            text,
            nofollow,
        });
    }

    for img in doc.select(&IMG) {
        let el = img.value();
        data.image_count += 1;
        // alt="" is fine (decorative image); a missing attribute is not.
        if el.attr("alt").is_none() {
            data.images_missing_alt += 1;
        }
        if let Some(url) = el.attr("src").and_then(|src| urls::resolve(&base, src)) {
            data.links.push(Link {
                url: url.into(),
                kind: LinkKind::Image,
                text: clean(el.attr("alt").unwrap_or_default()),
                nofollow: false,
            });
        }
    }

    if page_url.scheme() == "https" {
        data.mixed_content = doc
            .select(&SUBRESOURCE)
            .filter_map(|el| el.value().attr("src").or_else(|| el.value().attr("href")))
            .filter(|src| {
                src.trim_start()
                    .get(..7)
                    .is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"))
            })
            .count();
    }

    data
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<!doctype html>
<html lang="es">
<head>
  <title>  Zapatos de
    montaña </title>
  <meta name="Description" content="Los mejores zapatos.">
  <meta name="robots" content="noindex, follow">
  <meta name="viewport" content="width=device-width">
  <meta property="og:title" content="Zapatos">
  <link rel="canonical" href="/zapatos">
  <link rel="alternate" hreflang="en" href="https://shop.test/en/shoes">
  <script type="application/ld+json">{"@type":"Product"}</script>
</head>
<body>
  <h1>Zapatos <em>de montaña</em></h1>
  <h1></h1>
  <h2>Uno</h2><h2>Dos</h2>
  <p>Texto visible aquí.</p>
  <script>var oculto = "no cuenta";</script>
  <style>.x { color: red }</style>
  <a href="/botas#tallas">Botas</a>
  <a href="https://otra.test/" rel="noopener NOFOLLOW">Fuera</a>
  <a href="mailto:hola@shop.test">Correo</a>
  <a href="#arriba">Arriba</a>
  <a href="/logo"><img src="/logo.png" alt="Inicio"></a>
  <img src="http://cdn.test/foto.jpg">
  <img src="data:image/gif;base64,R0lG" alt="">
</body>
</html>"##;

    fn parsed() -> HtmlData {
        parse(
            PAGE,
            &Url::parse("https://shop.test/zapatos?color=rojo").unwrap(),
        )
    }

    #[test]
    fn head_fields() {
        let d = parsed();
        assert_eq!(d.title.as_deref(), Some("Zapatos de montaña"));
        assert_eq!(d.title_count, 1);
        assert_eq!(d.description.as_deref(), Some("Los mejores zapatos."));
        assert_eq!(d.meta_robots.as_deref(), Some("noindex, follow"));
        assert_eq!(d.canonical.as_deref(), Some("https://shop.test/zapatos"));
        assert_eq!(d.lang.as_deref(), Some("es"));
        assert!(d.has_viewport);
        assert!(d.has_open_graph);
        assert_eq!(d.json_ld_count, 1);
        assert_eq!(d.hreflang.len(), 1);
        assert_eq!(d.hreflang[0].lang, "en");
    }

    #[test]
    fn headings_and_text() {
        let d = parsed();
        assert_eq!(d.h1, vec!["Zapatos de montaña"]);
        assert_eq!(d.h2_count, 2);
        // "Zapatos de montaña" + "Uno" "Dos" + "Texto visible aquí." + link texts
        assert_eq!(d.word_count, 12);
    }

    #[test]
    fn links_and_images() {
        let d = parsed();
        let anchors: Vec<_> = d
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Anchor)
            .collect();
        let urls: Vec<_> = anchors.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://shop.test/botas",
                "https://otra.test/",
                "https://shop.test/logo"
            ]
        );
        assert!(!anchors[0].nofollow);
        assert!(anchors[1].nofollow);
        assert_eq!(anchors[2].text, "Inicio");

        let images: Vec<_> = d
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Image)
            .collect();
        assert_eq!(images.len(), 2);
        assert_eq!(d.image_count, 3);
        assert_eq!(d.images_missing_alt, 1);
        assert_eq!(d.mixed_content, 1);
    }

    #[test]
    fn base_href_changes_resolution() {
        let html = r#"<html><head><base href="https://cdn.test/assets/"></head>
            <body><a href="doc.html">Doc</a></body></html>"#;
        let d = parse(html, &Url::parse("https://shop.test/").unwrap());
        assert_eq!(d.links[0].url, "https://cdn.test/assets/doc.html");
    }

    #[test]
    fn missing_everything() {
        let d = parse("<p>hola</p>", &Url::parse("https://shop.test/").unwrap());
        assert_eq!(d.title, None);
        assert_eq!(d.title_count, 0);
        assert_eq!(d.description, None);
        assert_eq!(d.canonical, None);
        assert!(d.h1.is_empty());
        assert_eq!(d.word_count, 1);
    }

    #[test]
    fn decode_uses_header_then_meta_then_utf8() {
        let latin1 = b"<title>Espa\xf1a</title>";
        assert!(decode(latin1, Some("text/html; charset=ISO-8859-1")).contains("España"));

        let with_meta = b"<meta charset=\"windows-1252\"><title>Espa\xf1a</title>";
        assert!(decode(with_meta, Some("text/html")).contains("España"));

        let utf8 = "<title>España</title>".as_bytes();
        assert!(decode(utf8, None).contains("España"));
    }
}
