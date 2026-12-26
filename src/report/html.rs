//! `report.html`: the crawl as one page that opens offline.
//!
//! The page is `assets/report.html`, with its style, its script, the words of
//! one language (`assets/en.js`, `assets/es.js`), the typefaces and the data put in the places
//! marked `{{like_this}}`. The script draws everything from the data.
//!
//! Nothing taken from the crawled site is written as HTML here. It only
//! travels in the data block, as JSON in which no character can end the
//! element that holds it ([`ScriptSafe`]); the script escapes it before
//! drawing it, and the page forbids any script but its own.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Write};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde::{Serialize, Serializer};

use super::Summary;
use crate::checks::{
    DEEP_CLICKS, DESCRIPTION_MAX, DESCRIPTION_MIN, Issue, RULES, SLOW_MS, TITLE_MAX, TITLE_MIN,
};
use crate::config::Settings;
use crate::detail::{Part, failure};
use crate::explanations::{Lang, explanation_for, title_for};
use crate::model::{CrawlResult, HtmlData, LinkKind, Page, RobotsInfo, SitemapFile};
use crate::{BRAND, REPOSITORY};

const PAGE: &str = include_str!("assets/report.html");
const CSS: &str = include_str!("assets/report.css");
const SCRIPT: &str = include_str!("assets/report.js");

/// Version of the shape of the embedded data.
const DATA_VERSION: u32 = 1;
/// Linking pages listed for each URL (the count is always exact).
const INLINKS_MAX: usize = 12;
/// Main headings listed for each page.
const H1_MAX: usize = 10;
/// Texts taken from a page are cut at this length, so that one page with a
/// huge title cannot make the report unreadable.
const TEXT_MAX: usize = 1000;

struct Face {
    family: &'static str,
    weight: u16,
    woff2: &'static [u8],
}

const FACES: [Face; 3] = [
    Face {
        family: "Barlow Condensed",
        weight: 700,
        woff2: include_bytes!("assets/fonts/BarlowCondensed-Bold.latin.woff2"),
    },
    Face {
        family: "Barlow",
        weight: 500,
        woff2: include_bytes!("assets/fonts/Barlow-Medium.latin.woff2"),
    },
    Face {
        family: "Barlow",
        weight: 600,
        woff2: include_bytes!("assets/fonts/Barlow-SemiBold.latin.woff2"),
    },
];

/// Travels in every report: the licence asks for the notice to go with the
/// fonts.
const FONTS_NOTICE: &str = "\
/* Barlow 1.408, by Jeremy Tribby, cut to Latin characters by Google Fonts.
   Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
   SIL Open Font License 1.1: https://openfontlicense.org

   The ascent and descent are those of Bahnschrift, the next face in the list,
   so a line of text sits at the same height with either of them. */
";

/// The words of the report in one language.
fn words(lang: Lang) -> &'static str {
    match lang {
        Lang::En => include_str!("assets/en.js"),
        Lang::Es => include_str!("assets/es.js"),
    }
}

/// What a viewer that does not run scripts shows, such as the preview of an
/// attachment.
fn no_script(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "This report needs JavaScript. Open the file in a web browser.",
        Lang::Es => "Este informe necesita JavaScript. Abre el archivo en un navegador.",
    }
}

/// Write the report of `crawl` to `out`.
pub fn write(
    out: &mut impl Write,
    crawl: &CrawlResult,
    issues: &[Issue],
    lang: Lang,
) -> io::Result<()> {
    let nonce = nonce();
    // The markers are looked for in the template only, never in what takes
    // their place.
    let mut rest = PAGE;
    while let Some((before, marked)) = rest.split_once("{{") {
        let (name, after) = marked.split_once("}}").expect("a marker is closed");
        out.write_all(before.as_bytes())?;
        match name {
            "brand" => out.write_all(BRAND.as_bytes())?,
            "repository" => out.write_all(REPOSITORY.as_bytes())?,
            "repository_short" => {
                out.write_all(REPOSITORY.trim_start_matches("https://").as_bytes())?;
            }
            "lang" => out.write_all(lang.code().as_bytes())?,
            "nonce" => out.write_all(nonce.as_bytes())?,
            "noscript" => out.write_all(no_script(lang).as_bytes())?,
            "fonts" => write_fonts(out)?,
            "css" => out.write_all(CSS.as_bytes())?,
            "text" => out.write_all(words(lang).as_bytes())?,
            "script" => out.write_all(SCRIPT.as_bytes())?,
            "data" => write_data(out, &Data::new(crawl, issues, lang))?,
            _ => unreachable!("unknown marker {name}"),
        }
        rest = after;
    }
    out.write_all(rest.as_bytes())
}

fn write_fonts(out: &mut impl Write) -> io::Result<()> {
    out.write_all(FONTS_NOTICE.as_bytes())?;
    for face in &FACES {
        write!(
            out,
            "@font-face {{\n  \
             font-family: \"{}\"; font-weight: {}; font-display: block;\n  \
             ascent-override: 79.4%; descent-override: 20.6%; line-gap-override: 0%;\n  \
             src: url(data:font/woff2;base64,{}) format(\"woff2\");\n}}\n",
            face.family,
            face.weight,
            BASE64_STANDARD.encode(face.woff2)
        )?;
    }
    Ok(())
}

/// The key that lets the scripts of the page run, and no other. It is made
/// after the crawl, so no crawled page can know it.
fn nonce() -> String {
    // Every `RandomState` has its own random keys.
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random())
}

fn write_data(out: &mut impl Write, data: &impl Serialize) -> io::Result<()> {
    let mut serializer = serde_json::Serializer::with_formatter(out, ScriptSafe);
    data.serialize(&mut serializer).map_err(io::Error::from)
}

/// JSON that can sit inside a `<script>` element whatever its strings say:
/// `</script>` and `<!--` cannot appear in it. U+2028 and U+2029, which end a
/// line in some JavaScript engines, are escaped as well.
struct ScriptSafe;

impl serde_json::ser::Formatter for ScriptSafe {
    fn write_string_fragment<W>(&mut self, writer: &mut W, fragment: &str) -> io::Result<()>
    where
        W: ?Sized + Write,
    {
        let mut rest = fragment;
        while let Some(at) = rest.find(['<', '>', '&', '\u{2028}', '\u{2029}']) {
            let c = rest[at..].chars().next().expect("a character was found");
            writer.write_all(&rest.as_bytes()[..at])?;
            write!(writer, "\\u{:04x}", u32::from(c))?;
            rest = &rest[at + c.len_utf8()..];
        }
        writer.write_all(rest.as_bytes())
    }
}

// ---------------------------------------------------------------- the data
//
// The keys are short, and the ones whose value says nothing (null, false,
// empty, zero where zero is the usual case) are left out: that is what keeps
// 10,000 URLs in about 5 MB. A URL of the crawl is named by its position in
// `pages`.

#[derive(Serialize)]
struct Data<'a> {
    v: u32,
    tool: &'static str,
    version: &'static str,
    seed: &'a str,
    started: &'a str,
    command: String,
    settings: &'a Settings,
    /// Seconds.
    duration: f64,
    truncated: bool,
    interrupted: bool,
    robots: Option<&'a RobotsInfo>,
    sitemaps: Cow<'a, [SitemapFile]>,
    sitemap_urls: usize,
    summary: Summary,
    limits: Limits,
    /// Code, severity, title, what it means, why it matters, how to fix it.
    rules: Vec<[&'static str; 6]>,
    pages: Vec<PageRow<'a>>,
    issues: Vec<IssueRow<'a>>,
}

/// The thresholds of the checks, which the report explains.
#[derive(Serialize)]
struct Limits {
    title: [usize; 2],
    description: [usize; 2],
    slow_ms: u64,
    deep_clicks: u32,
}

/// A URL: its position in `pages`, or itself when it is not one of them.
#[derive(Serialize)]
#[serde(untagged)]
enum Target<'a> {
    Page(usize),
    Url(&'a str),
}

#[derive(Serialize)]
struct PageRow<'a> {
    /// The URL.
    u: &'a str,
    /// It is on another site.
    #[serde(skip_serializing_if = "is_false")]
    x: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    s: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    e: Option<Cow<'a, str>>,
    /// Content type, without its parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    ct: Option<Cow<'a, str>>,
    /// Where it redirects.
    #[serde(skip_serializing_if = "Option::is_none")]
    r: Option<Target<'a>>,
    /// Clicks from the start page.
    #[serde(skip_serializing_if = "Option::is_none")]
    d: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
    /// Size in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    b: Option<u64>,
    /// Blocked by robots.txt.
    #[serde(skip_serializing_if = "is_false")]
    rb: bool,
    /// In the sitemap.
    #[serde(skip_serializing_if = "is_false")]
    sm: bool,
    /// X-Robots-Tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    xr: Option<Cow<'a, str>>,
    /// Indexable, and the reason when it is not.
    #[serde(skip_serializing_if = "is_false")]
    ix: bool,
    #[serde(skip_serializing_if = "str::is_empty")]
    why: &'static str,
    /// How many pages link to it, and the first ones.
    #[serde(skip_serializing_if = "is_zero")]
    n: usize,
    #[serde(rename = "in", skip_serializing_if = "Vec::is_empty")]
    inlinks: Vec<Inlink<'a>>,
    /// A page one click closer to the start that links here, or the URL that
    /// redirects here.
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<usize>,
    /// Only for pages that were read.
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<HtmlRow<'a>>,
}

/// Page, link text, 1 when it is an image, 1 when it is nofollow.
#[derive(Serialize, Clone)]
struct Inlink<'a>(usize, Cow<'a, str>, u8, u8);

#[derive(Serialize)]
struct HtmlRow<'a> {
    /// Title, its length when it comes cut and the number of tags when there
    /// are several. The same for the description.
    #[serde(skip_serializing_if = "Option::is_none")]
    t: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tl: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tn: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ds: Option<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dl: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dn: Option<usize>,
    /// Meta robots.
    #[serde(skip_serializing_if = "Option::is_none")]
    mr: Option<Cow<'a, str>>,
    /// Canonical, and the number of tags when there are several.
    #[serde(skip_serializing_if = "Option::is_none")]
    c: Option<CanonicalRef<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cn: Option<usize>,
    /// Main headings, and how many there are when some are left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    h1: Vec<Cow<'a, str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hn: Option<usize>,
    /// Number of `<h2>`.
    #[serde(skip_serializing_if = "is_zero")]
    h2: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    lang: Option<Cow<'a, str>>,
    /// 0 when there is no viewport.
    #[serde(skip_serializing_if = "Option::is_none")]
    vp: Option<u8>,
    /// Words.
    w: usize,
    #[serde(skip_serializing_if = "is_zero")]
    img: usize,
    /// Images without alt.
    #[serde(skip_serializing_if = "is_zero")]
    alt: usize,
    /// JSON-LD blocks.
    #[serde(skip_serializing_if = "is_zero")]
    ld: usize,
    #[serde(skip_serializing_if = "is_false")]
    og: bool,
    /// Insecure resources.
    #[serde(skip_serializing_if = "is_zero")]
    mx: usize,
    /// Links to this site and to others.
    #[serde(skip_serializing_if = "is_zero")]
    li: usize,
    #[serde(skip_serializing_if = "is_zero")]
    le: usize,
    /// hreflang entries.
    #[serde(skip_serializing_if = "is_zero")]
    hl: usize,
}

/// 1 when the canonical is the page itself.
#[derive(Serialize)]
#[serde(untagged)]
enum CanonicalRef<'a> {
    Itself(u8),
    Url(&'a str),
}

/// Rule, page (or -1), detail and, when it is not about one of the pages, the
/// URL.
#[derive(Serialize)]
#[serde(untagged)]
enum IssueRow<'a> {
    OnPage(usize, usize, Vec<Piece<'a>>),
    Elsewhere(usize, i8, Vec<Piece<'a>>, &'a str),
}

/// A piece of a detail: our words as a string, a page of the crawl as its
/// position, another URL as `["https://…"]` and words of the page as
/// `{"q": "…"}`.
enum Piece<'a> {
    Text(String),
    Page(usize),
    Url(&'a str),
    Quote(Cow<'a, str>),
}

impl Serialize for Piece<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Piece::Text(text) => s.serialize_str(text),
            Piece::Page(page) => page.serialize(s),
            Piece::Url(url) => [url].serialize(s),
            Piece::Quote(text) => s.collect_map([("q", text)]),
        }
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

/// `text` cut at [`TEXT_MAX`] characters, and its length if it was cut.
fn clip(text: &str) -> (Cow<'_, str>, Option<usize>) {
    match text.char_indices().nth(TEXT_MAX) {
        None => (Cow::Borrowed(text), None),
        Some((end, _)) => (
            Cow::Owned(format!("{}…", &text[..end])),
            Some(text.chars().count()),
        ),
    }
}

fn clipped(text: &Option<String>) -> Option<Cow<'_, str>> {
    text.as_deref().map(|text| clip(text).0)
}

impl<'a> Data<'a> {
    fn new(crawl: &'a CrawlResult, issues: &'a [Issue], lang: Lang) -> Self {
        let index: HashMap<&str, usize> = crawl
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| (page.url.as_str(), i))
            .collect();
        let rules = RULES
            .iter()
            .map(|rule| {
                let texts = explanation_for(rule.code, lang).expect("every rule is explained");
                [
                    rule.code,
                    rule.severity.as_str(),
                    title_for(rule, lang),
                    texts.meaning,
                    texts.why,
                    texts.fix,
                ]
            })
            .collect();
        Self {
            v: DATA_VERSION,
            tool: BRAND,
            version: env!("CARGO_PKG_VERSION"),
            seed: &crawl.seed,
            started: &crawl.started,
            command: command(crawl, lang),
            settings: &crawl.settings,
            duration: crawl.duration.as_secs_f64(),
            truncated: crawl.truncated,
            interrupted: crawl.interrupted,
            robots: crawl.robots.as_ref(),
            sitemaps: sitemaps(crawl, lang),
            sitemap_urls: crawl.sitemap_urls,
            summary: Summary::new(crawl, issues),
            limits: Limits {
                title: [TITLE_MIN, TITLE_MAX],
                description: [DESCRIPTION_MIN, DESCRIPTION_MAX],
                slow_ms: SLOW_MS,
                deep_clicks: DEEP_CLICKS,
            },
            rules,
            pages: page_rows(crawl, &index, lang),
            issues: issue_rows(issues, &index, lang),
        }
    }
}

/// The command that repeats the crawl and writes this same report. The one in
/// `crawl.json` does not name the language: it is data.
fn command(crawl: &CrawlResult, lang: Lang) -> String {
    let mut command = crawl.command.clone();
    if lang != Lang::default() {
        command.push_str(" --lang ");
        command.push_str(lang.code());
    }
    command
}

/// The sitemaps, with the reasons of the ones that failed in `lang`.
fn sitemaps(crawl: &CrawlResult, lang: Lang) -> Cow<'_, [SitemapFile]> {
    if lang == Lang::En {
        return Cow::Borrowed(&crawl.sitemaps);
    }
    let mut sitemaps = crawl.sitemaps.clone();
    for file in &mut sitemaps {
        file.error = file
            .error
            .as_deref()
            .map(|error| failure(error, lang).into_owned());
    }
    Cow::Owned(sitemaps)
}

/// The pages that link to one URL.
#[derive(Default)]
struct Inlinks<'a> {
    from: HashSet<usize>,
    first: Vec<Inlink<'a>>,
    /// The first one that is a click closer to the start.
    closer: Option<usize>,
}

fn page_rows<'a>(
    crawl: &'a CrawlResult,
    index: &HashMap<&str, usize>,
    lang: Lang,
) -> Vec<PageRow<'a>> {
    let mut inlinks: Vec<Inlinks> = Vec::new();
    inlinks.resize_with(crawl.pages.len(), Inlinks::default);
    for edge in &crawl.edges {
        let (Some(&from), Some(&to)) = (index.get(edge.from.as_str()), index.get(edge.to.as_str()))
        else {
            continue;
        };
        let links = &mut inlinks[to];
        if from == to || !links.from.insert(from) {
            continue;
        }
        if links.first.len() < INLINKS_MAX {
            links.first.push(Inlink(
                from,
                clip(&edge.text).0,
                (edge.kind == LinkKind::Image).into(),
                edge.nofollow.into(),
            ));
        }
        let (source, target) = (&crawl.pages[from], &crawl.pages[to]);
        if links.closer.is_none()
            && source.internal
            && source.depth.is_some()
            && source.depth.map(|depth| depth + 1) == target.depth
        {
            links.closer = Some(from);
        }
    }

    // A redirect costs no click: it is at the same depth as its target.
    let mut redirected: HashMap<(&str, Option<u32>), usize> = HashMap::new();
    for (i, page) in crawl.pages.iter().enumerate() {
        if let Some(target) = &page.redirect_to {
            redirected.entry((target, page.depth)).or_insert(i);
        }
    }

    crawl
        .pages
        .iter()
        .zip(inlinks)
        .map(|(page, links)| {
            let (indexable, why) = page.indexability();
            let via = match page.depth {
                None | Some(0) => None,
                Some(_) => links
                    .closer
                    .or_else(|| redirected.get(&(page.url.as_str(), page.depth)).copied()),
            };
            PageRow {
                u: &page.url,
                x: !page.internal,
                s: page.status,
                e: page.error.as_deref().map(|error| failure(error, lang)),
                ct: page
                    .content_type
                    .as_deref()
                    .map(|value| clip(value.split(';').next().unwrap_or_default().trim()).0),
                r: page.redirect_to.as_deref().map(|url| match index.get(url) {
                    Some(&page) => Target::Page(page),
                    None => Target::Url(url),
                }),
                d: page.depth,
                ms: page.response_ms,
                b: page.size_bytes,
                rb: page.blocked_by_robots,
                sm: page.in_sitemap,
                xr: clipped(&page.x_robots_tag),
                ix: page.internal && indexable,
                why: if page.internal { why } else { "" },
                n: links.from.len(),
                inlinks: links.first,
                via,
                h: page.html.as_ref().map(|html| html_row(page, html)),
            }
        })
        .collect()
}

fn html_row<'a>(page: &'a Page, html: &'a HtmlData) -> HtmlRow<'a> {
    let several = |count: usize| (count > 1).then_some(count);
    let (title, title_length) = html.title.as_deref().map(clip).unzip();
    let (description, description_length) = html.description.as_deref().map(clip).unzip();
    HtmlRow {
        t: title,
        tl: title_length.flatten(),
        tn: several(html.title_count),
        ds: description,
        dl: description_length.flatten(),
        dn: several(html.description_count),
        mr: clipped(&html.meta_robots),
        c: html.canonical.as_deref().map(|url| {
            if url == page.url {
                CanonicalRef::Itself(1)
            } else {
                CanonicalRef::Url(url)
            }
        }),
        cn: several(html.canonical_count),
        h1: html
            .h1
            .iter()
            .take(H1_MAX)
            .map(|text| clip(text).0)
            .collect(),
        hn: (html.h1.len() > H1_MAX).then_some(html.h1.len()),
        h2: html.h2_count,
        lang: clipped(&html.lang),
        vp: (!html.has_viewport).then_some(0),
        w: html.word_count,
        img: html.image_count,
        alt: html.images_missing_alt,
        ld: html.json_ld_count,
        og: html.has_open_graph,
        mx: html.mixed_content,
        li: html.internal_links,
        le: html.external_links,
        hl: html.hreflang.len(),
    }
}

fn issue_rows<'a>(
    issues: &'a [Issue],
    index: &HashMap<&str, usize>,
    lang: Lang,
) -> Vec<IssueRow<'a>> {
    let rules: HashMap<&str, usize> = RULES
        .iter()
        .enumerate()
        .map(|(i, rule)| (rule.code, i))
        .collect();
    issues
        .iter()
        .map(|issue| {
            let rule = rules[issue.code];
            let detail = issue
                .data
                .parts(lang)
                .into_iter()
                .map(|part| match part {
                    Part::Text(text) => Piece::Text(text),
                    Part::Quote(text) => Piece::Quote(clip(text).0),
                    Part::Url(url) => match index.get(url) {
                        Some(&page) => Piece::Page(page),
                        None => Piece::Url(url),
                    },
                })
                .collect();
            match index.get(issue.url.as_str()) {
                Some(&page) => IssueRow::OnPage(rule, page, detail),
                None => IssueRow::Elsewhere(rule, -1, detail, &issue.url),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn json(value: &impl Serialize) -> String {
        let mut out = Vec::new();
        write_data(&mut out, value).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn no_string_can_leave_the_data_block() {
        let hostile = "</script><script>alert(1)</script><!-- & \u{2028}\u{2029} \"\\\0ñ😀";
        let written = json(&[hostile]);
        assert!(!written.contains(['<', '>', '&', '\u{2028}', '\u{2029}', '\0']));
        assert!(written.contains(r"\u003c/script\u003e") && written.contains(r"\u2028\u2029"));
        let read: Vec<String> = serde_json::from_str(&written).unwrap();
        assert_eq!(read, [hostile]);
    }

    /// The page is one file: nothing in it is loaded from anywhere, and no
    /// piece can end the element it is put in.
    #[test]
    fn the_pieces_fit_together() {
        for &lang in Lang::ALL {
            for (name, piece) in [("css", CSS), ("script", SCRIPT), ("words", words(lang))] {
                let piece = piece.to_ascii_lowercase();
                for bad in [
                    "</script", "</style", "<!--", "@import", "fetch(", "import(",
                ] {
                    assert!(!piece.contains(bad), "{name}: {bad}");
                }
            }
        }
        assert!(!CSS.contains("url("));
        for bad in [" src=", "<link", "@import", "<iframe", "<img"] {
            assert!(!PAGE.contains(bad), "page: {bad}");
        }
    }

    /// The name of the program comes from `BRAND` and `NAME`, and only from
    /// there.
    #[test]
    fn the_name_is_not_written_in_the_assets() {
        for &lang in Lang::ALL {
            for piece in [PAGE, CSS, SCRIPT, words(lang)] {
                assert!(!piece.to_lowercase().contains(crate::NAME));
            }
        }
    }

    /// The keys of the object a file of words returns, with the ones they are
    /// inside of (`about.crawl`). It knows just enough JavaScript for these
    /// files: strings, templates, comments and brackets.
    fn keys(words: &str) -> BTreeSet<String> {
        let start = words.find("return {\n").expect("the object") + "return ".len();
        let code: Vec<char> = words[start..].chars().collect();
        let mut keys = BTreeSet::new();
        // The brackets that are open, each with the key it is the value of.
        let mut open: Vec<(char, String)> = Vec::new();
        // Strings and words since the last sign, and that sign.
        let (mut word, mut key, mut last) = (String::new(), String::new(), ' ');
        let mut i = 0;
        while i < code.len() {
            let c = code[i];
            let rest = |text: &str| code[i..].iter().take(text.len()).copied().eq(text.chars());
            if rest("//") {
                while code[i] != '\n' {
                    i += 1;
                }
            } else if rest("/**") {
                while !(code[i] == '*' && code[i + 1] == '/') {
                    i += 1;
                }
                i += 1;
            } else if c == '\'' || c == '`' {
                // The `${…}` of a template can have another one inside.
                let mut depth = 0;
                let mut text = String::new();
                i += 1;
                while depth > 0 || code[i] != c {
                    match code[i] {
                        '\\' => i += 1,
                        '{' if depth > 0 || code[i - 1] == '$' => depth += 1,
                        '}' if depth > 0 => depth -= 1,
                        _ => {}
                    }
                    text.push(code[i]);
                    i += 1;
                }
                word = text;
            } else if c.is_alphanumeric() || c == '_' {
                if i > 0 && !(code[i - 1].is_alphanumeric() || code[i - 1] == '_') {
                    word.clear();
                }
                word.push(c);
            } else if !c.is_whitespace() {
                let object = open.last().is_some_and(|(bracket, _)| *bracket == '{');
                // `name:` and `name,` after a bracket or a comma.
                if object && matches!(last, '{' | ',') && matches!(c, ':' | ',') && !word.is_empty()
                {
                    let path: Vec<&str> = open
                        .iter()
                        .map(|(_, key)| key.as_str())
                        .filter(|key| !key.is_empty())
                        .chain([word.as_str()])
                        .collect();
                    keys.insert(path.join("."));
                    key = word.clone();
                }
                match c {
                    '{' | '(' | '[' => {
                        let own = if last == ':' {
                            key.clone()
                        } else {
                            String::new()
                        };
                        open.push((c, own));
                    }
                    '}' | ')' | ']' => {
                        open.pop();
                        if open.is_empty() {
                            break;
                        }
                    }
                    _ => {}
                }
                word.clear();
                last = c;
            }
            i += 1;
        }
        keys
    }

    /// A word that is missing in one language would be an `undefined` in the
    /// report.
    #[test]
    fn every_language_has_the_same_words() {
        let english = keys(words(Lang::En));
        // The scanner sees the keys of every depth.
        for key in [
            "lang",
            "num",
            "pageHtml.skip",
            "severity.error.title",
            "reasons.404",
            "why.request failed",
            "lenses.response.groups.ok.label",
            "columns.inl.desc",
            "about.notes",
            "sheet.withTextHtml",
            "cannotCopy",
        ] {
            assert!(english.contains(key), "{key} was not found: {english:?}");
        }
        for &lang in Lang::ALL {
            let these = keys(words(lang));
            let missing: Vec<_> = english.difference(&these).collect();
            let extra: Vec<_> = these.difference(&english).collect();
            assert!(missing.is_empty(), "{lang:?} does not have {missing:?}");
            assert!(extra.is_empty(), "only {lang:?} has {extra:?}");
            // It says which language it is.
            assert!(words(lang).contains(&format!("\n    lang: '{}',", lang.code())));
        }
    }

    /// Every word the page asks for is in every language.
    #[test]
    fn the_words_of_the_page_are_in_every_language() {
        for &lang in Lang::ALL {
            let words = words(lang);
            for attribute in ["data-t", "data-t-label", "data-t-hint"] {
                for piece in PAGE.split(&format!(" {attribute}=\"")).skip(1) {
                    let key = piece.split('"').next().unwrap();
                    assert!(
                        words.contains(&format!("\n      {key}: '")),
                        "{lang:?}: {key}"
                    );
                }
            }
        }
    }

    #[test]
    fn long_texts_are_cut_and_say_so() {
        assert_eq!(clip("short"), ("short".into(), None));
        let exact = "ñ".repeat(TEXT_MAX);
        assert_eq!(clip(&exact), (exact.as_str().into(), None));
        let long = "ñ".repeat(TEXT_MAX + 1);
        let (cut, length) = clip(&long);
        assert_eq!(cut, format!("{exact}…"));
        assert_eq!(length, Some(TEXT_MAX + 1));
    }

    #[test]
    fn nonces_are_not_repeated() {
        assert_eq!(nonce().len(), 32);
        assert_ne!(nonce(), nonce());
    }
}
