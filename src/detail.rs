//! What was found on a URL, beyond the rule: numbers, other URLs, the text
//! of a title.
//!
//! [`Detail`] is the finding as data. [`Detail::parts`] says it as a phrase
//! in one language, keeping apart what we say, the URLs it names and the
//! words taken from the page, so that a report can link the first and mark
//! the second. To add a language, write its phrases next to [`english`].

use std::fmt;

use serde::Serialize;

use crate::explanations::Lang;
use crate::model::Page;

/// What the server answered, or why there is no answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    pub status: Option<u16>,
    pub error: Option<String>,
    pub blocked_by_robots: bool,
}

impl Answer {
    pub fn of(page: &Page) -> Self {
        Self {
            status: page.status,
            // A page can answer and fail later, while its body is read.
            error: page.error.clone().filter(|_| page.status.is_none()),
            blocked_by_robots: page.blocked_by_robots,
        }
    }
}

/// The pages that link to a URL.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinkedFrom {
    pub pages: usize,
    /// One of them.
    pub example: String,
}

/// A tag that a page should have once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tag {
    Title,
    Description,
    Canonical,
    H1,
}

/// In JSON, an object with the fields of its kind, or `null`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Detail {
    /// The rule says it all.
    #[default]
    None,
    /// A URL that does not answer 200.
    Answer {
        #[serde(flatten)]
        answer: Answer,
        redirect_to: Option<String>,
        linked_from: Option<LinkedFrom>,
    },
    Linked {
        linked_from: LinkedFrom,
    },
    RedirectLoop {
        redirect_path: Vec<String>,
    },
    RedirectChain {
        hops: usize,
        redirect_path: Vec<String>,
    },
    Canonical {
        canonical: String,
    },
    BrokenCanonical {
        canonical: String,
        canonical_answer: Answer,
    },
    /// A text that is too long or too short.
    Length {
        characters: usize,
        text: Option<String>,
    },
    Repeated {
        tag: Tag,
        count: usize,
    },
    Shared {
        other_pages: usize,
        /// One of them.
        example: String,
    },
    ImagesMissingAlt {
        images_missing_alt: usize,
        image_count: usize,
    },
    MixedContent {
        mixed_content: usize,
    },
    Slow {
        response_ms: u64,
    },
    Deep {
        depth: u32,
    },
    NoSitemap {
        tried: Vec<String>,
    },
}

/// A piece of a phrase.
#[derive(Debug, Clone, PartialEq)]
pub enum Part<'a> {
    /// Our own words.
    Text(String),
    /// A URL.
    Url(&'a str),
    /// Words taken from the page, in the language of the page.
    Quote(&'a str),
}

impl Detail {
    pub fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        match lang {
            Lang::En => english(self),
        }
    }
}

/// The phrase in English: the `detail` of `issues.csv` and `crawl.json`.
impl fmt::Display for Detail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in self.parts(Lang::En) {
            match part {
                Part::Text(text) => f.write_str(&text)?,
                Part::Url(text) | Part::Quote(text) => f.write_str(text)?,
            }
        }
        Ok(())
    }
}

/// `urls`, with `separator` between them.
fn joined<'a>(urls: &'a [String], separator: &str) -> Vec<Part<'a>> {
    let mut parts = Vec::new();
    for (i, url) in urls.iter().enumerate() {
        if i > 0 {
            parts.push(Part::Text(separator.into()));
        }
        parts.push(Part::Url(url));
    }
    parts
}

fn english(detail: &Detail) -> Vec<Part<'_>> {
    let text = |text: String| vec![Part::Text(text)];
    let plural = |n: usize, word: &str| {
        if n == 1 {
            format!("1 {word}")
        } else {
            format!("{n} {word}s")
        }
    };
    let answered = |answer: &Answer| match (answer.status, &answer.error) {
        (Some(status), _) => status.to_string(),
        (None, Some(error)) => error.clone(),
        (None, None) if answer.blocked_by_robots => "blocked by robots.txt".into(),
        (None, None) => "not fetched".into(),
    };
    let linked = |from: &LinkedFrom| format!("linked from {}, e.g. ", plural(from.pages, "page"));

    match detail {
        Detail::None => Vec::new(),
        Detail::Answer {
            answer,
            redirect_to,
            linked_from,
        } => {
            let mut said = answered(answer);
            let mut parts = Vec::new();
            if let Some(target) = redirect_to {
                parts.push(Part::Text(format!("{said} to ")));
                parts.push(Part::Url(target));
                said = String::new();
            }
            if let Some(from) = linked_from {
                said.push_str("; ");
                said.push_str(&linked(from));
                parts.push(Part::Text(said));
                parts.push(Part::Url(&from.example));
            } else if !said.is_empty() {
                parts.push(Part::Text(said));
            }
            parts
        }
        Detail::Linked { linked_from } => vec![
            Part::Text(linked(linked_from)),
            Part::Url(&linked_from.example),
        ],
        Detail::RedirectLoop { redirect_path } => joined(redirect_path, " -> "),
        Detail::RedirectChain {
            hops,
            redirect_path,
        } => {
            let mut parts = text(format!("{hops} hops: "));
            parts.extend(joined(redirect_path, " -> "));
            parts
        }
        Detail::Canonical { canonical } => {
            vec![Part::Text("canonical is ".into()), Part::Url(canonical)]
        }
        Detail::BrokenCanonical {
            canonical,
            canonical_answer,
        } => vec![
            Part::Text("canonical ".into()),
            Part::Url(canonical),
            Part::Text(format!(" answers {}", answered(canonical_answer))),
        ],
        Detail::Length {
            characters,
            text: None,
        } => text(format!("{characters} characters")),
        Detail::Length {
            characters,
            text: Some(quote),
        } => vec![
            Part::Text(format!("{characters} characters: ")),
            Part::Quote(quote),
        ],
        Detail::Repeated { tag, count } => text(match tag {
            Tag::Title => format!("{count} <title> tags"),
            Tag::Description => format!("{count} meta descriptions"),
            Tag::Canonical => format!("{count} canonical tags"),
            Tag::H1 => format!("{count} <h1> tags"),
        }),
        Detail::Shared {
            other_pages,
            example,
        } => vec![
            Part::Text(format!(
                "shared with {}, e.g. ",
                plural(*other_pages, "other page")
            )),
            Part::Url(example),
        ],
        Detail::ImagesMissingAlt {
            images_missing_alt,
            image_count,
        } => text(format!(
            "{images_missing_alt} of {}",
            plural(*image_count, "image")
        )),
        Detail::MixedContent { mixed_content } => text(plural(*mixed_content, "http:// resource")),
        Detail::Slow { response_ms } => text(format!("{response_ms} ms")),
        Detail::Deep { depth } => text(format!("{depth} clicks from the start page")),
        Detail::NoSitemap { tried } => {
            let mut parts = text("tried ".into());
            parts.extend(joined(tried, ", "));
            parts
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn answer(status: Option<u16>, error: Option<&str>) -> Answer {
        Answer {
            status,
            error: error.map(String::from),
            blocked_by_robots: false,
        }
    }

    fn from(pages: usize) -> LinkedFrom {
        LinkedFrom {
            pages,
            example: "https://a.com/".into(),
        }
    }

    /// The English phrases and the JSON are both a public format.
    #[test]
    fn every_detail_as_a_phrase_and_as_json() {
        let path = || vec!["https://a.com/1".into(), "https://a.com/2".into()];
        for (detail, phrase, json) in [
            (Detail::None, "", json!(null)),
            (
                Detail::Answer {
                    answer: answer(Some(404), None),
                    redirect_to: None,
                    linked_from: Some(from(2)),
                },
                "404; linked from 2 pages, e.g. https://a.com/",
                json!({
                    "status": 404, "error": null, "blocked_by_robots": false,
                    "redirect_to": null,
                    "linked_from": {"pages": 2, "example": "https://a.com/"}
                }),
            ),
            (
                Detail::Answer {
                    answer: answer(None, Some("timed out")),
                    redirect_to: None,
                    linked_from: None,
                },
                "timed out",
                json!({
                    "status": null, "error": "timed out", "blocked_by_robots": false,
                    "redirect_to": null, "linked_from": null
                }),
            ),
            (
                Detail::Answer {
                    answer: answer(Some(301), None),
                    redirect_to: Some("https://a.com/new".into()),
                    linked_from: Some(from(1)),
                },
                "301 to https://a.com/new; linked from 1 page, e.g. https://a.com/",
                json!({
                    "status": 301, "error": null, "blocked_by_robots": false,
                    "redirect_to": "https://a.com/new",
                    "linked_from": {"pages": 1, "example": "https://a.com/"}
                }),
            ),
            (
                Detail::Answer {
                    answer: answer(Some(302), None),
                    redirect_to: Some("https://a.com/new".into()),
                    linked_from: None,
                },
                "302 to https://a.com/new",
                json!({
                    "status": 302, "error": null, "blocked_by_robots": false,
                    "redirect_to": "https://a.com/new", "linked_from": null
                }),
            ),
            (
                Detail::Linked {
                    linked_from: from(3),
                },
                "linked from 3 pages, e.g. https://a.com/",
                json!({"linked_from": {"pages": 3, "example": "https://a.com/"}}),
            ),
            (
                Detail::RedirectLoop {
                    redirect_path: path(),
                },
                "https://a.com/1 -> https://a.com/2",
                json!({"redirect_path": ["https://a.com/1", "https://a.com/2"]}),
            ),
            (
                Detail::RedirectChain {
                    hops: 2,
                    redirect_path: path(),
                },
                "2 hops: https://a.com/1 -> https://a.com/2",
                json!({"hops": 2, "redirect_path": ["https://a.com/1", "https://a.com/2"]}),
            ),
            (
                Detail::Canonical {
                    canonical: "https://a.com/".into(),
                },
                "canonical is https://a.com/",
                json!({"canonical": "https://a.com/"}),
            ),
            (
                Detail::BrokenCanonical {
                    canonical: "https://a.com/x".into(),
                    canonical_answer: Answer {
                        blocked_by_robots: true,
                        ..answer(None, None)
                    },
                },
                "canonical https://a.com/x answers blocked by robots.txt",
                json!({
                    "canonical": "https://a.com/x",
                    "canonical_answer": {
                        "status": null, "error": null, "blocked_by_robots": true
                    }
                }),
            ),
            (
                Detail::Length {
                    characters: 5,
                    text: Some("Title".into()),
                },
                "5 characters: Title",
                json!({"characters": 5, "text": "Title"}),
            ),
            (
                Detail::Length {
                    characters: 200,
                    text: None,
                },
                "200 characters",
                json!({"characters": 200, "text": null}),
            ),
            (
                Detail::Repeated {
                    tag: Tag::Title,
                    count: 2,
                },
                "2 <title> tags",
                json!({"tag": "title", "count": 2}),
            ),
            (
                Detail::Repeated {
                    tag: Tag::Description,
                    count: 2,
                },
                "2 meta descriptions",
                json!({"tag": "description", "count": 2}),
            ),
            (
                Detail::Repeated {
                    tag: Tag::Canonical,
                    count: 3,
                },
                "3 canonical tags",
                json!({"tag": "canonical", "count": 3}),
            ),
            (
                Detail::Repeated {
                    tag: Tag::H1,
                    count: 2,
                },
                "2 <h1> tags",
                json!({"tag": "h1", "count": 2}),
            ),
            (
                Detail::Shared {
                    other_pages: 1,
                    example: "https://a.com/b".into(),
                },
                "shared with 1 other page, e.g. https://a.com/b",
                json!({"other_pages": 1, "example": "https://a.com/b"}),
            ),
            (
                Detail::ImagesMissingAlt {
                    images_missing_alt: 1,
                    image_count: 1,
                },
                "1 of 1 image",
                json!({"images_missing_alt": 1, "image_count": 1}),
            ),
            (
                Detail::MixedContent { mixed_content: 2 },
                "2 http:// resources",
                json!({"mixed_content": 2}),
            ),
            (
                Detail::Slow { response_ms: 2400 },
                "2400 ms",
                json!({"response_ms": 2400}),
            ),
            (
                Detail::Deep { depth: 6 },
                "6 clicks from the start page",
                json!({"depth": 6}),
            ),
            (
                Detail::NoSitemap { tried: path() },
                "tried https://a.com/1, https://a.com/2",
                json!({"tried": ["https://a.com/1", "https://a.com/2"]}),
            ),
        ] {
            assert_eq!(detail.to_string(), phrase);
            assert_eq!(serde_json::to_value(&detail).unwrap(), json, "{phrase}");
        }
    }

    #[test]
    fn urls_and_quotes_are_kept_apart() {
        let detail = Detail::Length {
            characters: 23,
            text: Some("See https://b.com/, now".into()),
        };
        assert_eq!(
            detail.parts(Lang::En),
            vec![
                Part::Text("23 characters: ".into()),
                Part::Quote("See https://b.com/, now"),
            ]
        );
    }
}
