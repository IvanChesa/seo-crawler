//! What was found on a URL, beyond the rule: numbers, other URLs, the text
//! of a title.
//!
//! [`Detail`] is the finding as data. [`Detail::parts`] says it as a phrase
//! in one language, keeping apart what we say, the URLs it names and the
//! words taken from the page, so that a report can link the first and mark
//! the second. To add a language, write its phrases next to [`english`]: from
//! the data, not from the English phrase.
//!
//! [`failure`] says why a request failed, which the crawler records in English.

use std::borrow::Cow;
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
            Lang::Es => spanish(self),
        }
    }

    /// The whole phrase as plain text.
    pub fn phrase(&self, lang: Lang) -> String {
        self.parts(lang)
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.as_str(),
                Part::Url(text) | Part::Quote(text) => text,
            })
            .collect()
    }
}

/// The phrase in English: the `detail` of `issues.csv` and `crawl.json`.
impl fmt::Display for Detail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.phrase(Lang::En))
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

/// `n` and the word that goes with it.
fn cantidad(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", Lang::Es.number(n), if n == 1 { one } else { many })
}

fn spanish(detail: &Detail) -> Vec<Part<'_>> {
    let text = |text: String| vec![Part::Text(text)];
    let answered = |answer: &Answer| match (answer.status, &answer.error) {
        (Some(status), _) => format!("responde {status}"),
        (None, Some(error)) => format!("no responde: {}", failure(error, Lang::Es)),
        (None, None) if answer.blocked_by_robots => "bloqueada por robots.txt".into(),
        (None, None) => "no se ha pedido".into(),
    };
    // With a single page there is no example to give: it is that one.
    let linked = |from: &LinkedFrom| match from.pages {
        1 => "enlazada desde 1 página: ".into(),
        n => format!(
            "enlazada desde {} páginas, por ejemplo ",
            Lang::Es.number(n)
        ),
    };

    match detail {
        Detail::None => Vec::new(),
        Detail::Answer {
            answer,
            redirect_to,
            linked_from,
        } => {
            let mut parts = match (redirect_to, answer.status) {
                (Some(target), Some(status)) => vec![
                    Part::Text(format!("redirige ({status}) a ")),
                    Part::Url(target),
                ],
                _ => text(answered(answer)),
            };
            if let Some(from) = linked_from {
                let linked = format!("; {}", linked(from));
                match parts.last_mut() {
                    Some(Part::Text(said)) => said.push_str(&linked),
                    _ => parts.push(Part::Text(linked)),
                }
                parts.push(Part::Url(&from.example));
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
            let mut parts = text(format!("{}: ", cantidad(*hops, "salto", "saltos")));
            parts.extend(joined(redirect_path, " -> "));
            parts
        }
        Detail::Canonical { canonical } => {
            vec![Part::Text("su canonical es ".into()), Part::Url(canonical)]
        }
        Detail::BrokenCanonical {
            canonical,
            canonical_answer,
        } => vec![
            Part::Text("su canonical es ".into()),
            Part::Url(canonical),
            Part::Text(match answered(canonical_answer) {
                said if canonical_answer.blocked_by_robots => format!(", {said}"),
                said => format!(", que {said}"),
            }),
        ],
        Detail::Length {
            characters,
            text: None,
        } => text(cantidad(*characters, "carácter", "caracteres")),
        Detail::Length {
            characters,
            text: Some(quote),
        } => vec![
            Part::Text(format!(
                "{}: ",
                cantidad(*characters, "carácter", "caracteres")
            )),
            Part::Quote(quote),
        ],
        Detail::Repeated { tag, count } => text(match tag {
            Tag::Title => cantidad(*count, "etiqueta <title>", "etiquetas <title>"),
            Tag::Description => cantidad(*count, "meta description", "meta descriptions"),
            Tag::Canonical => cantidad(*count, "etiqueta canonical", "etiquetas canonical"),
            Tag::H1 => cantidad(*count, "etiqueta <h1>", "etiquetas <h1>"),
        }),
        Detail::Shared {
            other_pages,
            example,
        } => vec![
            Part::Text(match other_pages {
                1 => "también en otra página: ".into(),
                n => format!(
                    "también en otras {} páginas, por ejemplo ",
                    Lang::Es.number(*n)
                ),
            }),
            Part::Url(example),
        ],
        Detail::ImagesMissingAlt {
            images_missing_alt,
            image_count,
        } => text(format!(
            "{} de {}",
            Lang::Es.number(*images_missing_alt),
            cantidad(*image_count, "imagen", "imágenes")
        )),
        Detail::MixedContent { mixed_content } => text(cantidad(
            *mixed_content,
            "recurso por HTTP",
            "recursos por HTTP",
        )),
        Detail::Slow { response_ms } => text(format!("{} ms", Lang::Es.number(*response_ms))),
        Detail::Deep { depth } => text(format!(
            "a {} de la página de inicio",
            cantidad(*depth as usize, "clic", "clics")
        )),
        Detail::NoSitemap { tried } => {
            let mut parts = text("se ha buscado en ".into());
            parts.extend(joined(tried, ", "));
            parts
        }
    }
}

/// Why a request failed, as [`crate::crawler::describe_error`] recorded it,
/// in `lang`.
///
/// What it recorded is a kind, in English, and the cause that the system or a
/// library gave, in whatever language they speak. The usual causes are told
/// here in our own words; any other is quoted as it came, because it may be
/// the only clue there is.
pub fn failure(error: &str, lang: Lang) -> Cow<'_, str> {
    match lang {
        Lang::En => Cow::Borrowed(error),
        Lang::Es => Cow::Owned(failure_in_spanish(error)),
    }
}

fn failure_in_spanish(error: &str) -> String {
    let (kind, cause) = error.split_once(": ").unwrap_or((error, ""));
    let said = match kind {
        "timed out" => "se agotó el tiempo de espera",
        "connection failed" => "falló la conexión",
        "redirect failed" => "falló la redirección",
        "bad response body" => "la respuesta llegó incompleta o dañada",
        "request failed" => "falló la petición",
        // Not one of ours: a message we know nothing about.
        _ => return format!("falló la petición («{error}»)"),
    };
    if cause.is_empty() {
        return said.into();
    }
    // The number of the error does not depend on the language of the system.
    let code: Option<i64> = cause
        .rsplit_once("(os error ")
        .and_then(|(_, rest)| rest.split(')').next()?.parse().ok());
    let lower = cause.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    let known = match code {
        // Linux, macOS, Windows.
        Some(111 | 61 | 10061) => Some("el servidor rechazó la conexión"),
        Some(104 | 54 | 10054) => Some("el servidor cortó la conexión"),
        Some(110 | 60 | 10060) => Some("el servidor no contestó"),
        Some(11001 | 11002 | 11004) => Some("no se encontró el dominio"),
        // Schannel, the TLS of Windows: SEC_E_CERT_EXPIRED,
        // SEC_E_UNTRUSTED_ROOT and SEC_E_WRONG_PRINCIPAL, and the CERT_E_*
        // that mean the same.
        Some(-2146893016 | -2146762495) => Some("el certificado ha caducado"),
        Some(-2146893019 | -2146762487) => Some("el certificado no es de confianza"),
        Some(-2146893022 | -2146762481) => Some("el certificado es de otro dominio"),
        _ if says(&[
            "failed to lookup address",
            "name or service not known",
            "nodename nor servname",
            "no address associated",
        ]) =>
        {
            Some("no se encontró el dominio")
        }
        _ if says(&["connection closed before message completed"]) => {
            Some("el servidor cerró la conexión")
        }
        // rustls, the TLS of Linux and macOS.
        _ if says(&["invalid peer certificate"]) => Some(if says(&["expired"]) {
            "el certificado ha caducado"
        } else if says(&["notvalidforname", "not valid for name"]) {
            "el certificado es de otro dominio"
        } else if says(&["unknownissuer"]) {
            "el certificado no es de confianza"
        } else {
            "el certificado no es válido"
        }),
        _ => None,
    };
    match known {
        // The cause says it all, and better.
        Some(known) => known.into(),
        None => format!("{said} («{cause}»)"),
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

    /// Written from the data: with a single page there is no "for example",
    /// and singulars and plurals agree.
    #[test]
    fn every_detail_in_spanish() {
        let path = || vec!["https://a.com/1".into(), "https://a.com/2".into()];
        let blocked = || Answer {
            blocked_by_robots: true,
            ..answer(None, None)
        };
        let answered = |answer, redirect_to: Option<&str>, linked_from| Detail::Answer {
            answer,
            redirect_to: redirect_to.map(String::from),
            linked_from,
        };
        let length = |characters, text: Option<&str>| Detail::Length {
            characters,
            text: text.map(String::from),
        };
        let repeated = |tag, count| Detail::Repeated { tag, count };
        let shared = |other_pages| Detail::Shared {
            other_pages,
            example: "https://a.com/b".into(),
        };
        let canonical = |canonical_answer| Detail::BrokenCanonical {
            canonical: "https://a.com/x".into(),
            canonical_answer,
        };
        for (detail, phrase) in [
            (Detail::None, ""),
            (
                answered(answer(Some(404), None), None, None),
                "responde 404",
            ),
            (
                answered(answer(Some(404), None), None, Some(from(1))),
                "responde 404; enlazada desde 1 página: https://a.com/",
            ),
            (
                answered(answer(Some(404), None), None, Some(from(12_000))),
                "responde 404; enlazada desde 12.000 páginas, por ejemplo https://a.com/",
            ),
            (
                answered(answer(None, Some("timed out")), None, Some(from(2))),
                "no responde: se agotó el tiempo de espera; enlazada desde 2 páginas, \
                 por ejemplo https://a.com/",
            ),
            (
                answered(
                    answer(Some(301), None),
                    Some("https://a.com/new"),
                    Some(from(1)),
                ),
                "redirige (301) a https://a.com/new; enlazada desde 1 página: https://a.com/",
            ),
            (
                answered(answer(Some(302), None), Some("https://a.com/new"), None),
                "redirige (302) a https://a.com/new",
            ),
            (answered(blocked(), None, None), "bloqueada por robots.txt"),
            (answered(answer(None, None), None, None), "no se ha pedido"),
            (
                Detail::Linked {
                    linked_from: from(3),
                },
                "enlazada desde 3 páginas, por ejemplo https://a.com/",
            ),
            (
                Detail::RedirectLoop {
                    redirect_path: path(),
                },
                "https://a.com/1 -> https://a.com/2",
            ),
            (
                Detail::RedirectChain {
                    hops: 2,
                    redirect_path: path(),
                },
                "2 saltos: https://a.com/1 -> https://a.com/2",
            ),
            (
                Detail::Canonical {
                    canonical: "https://a.com/".into(),
                },
                "su canonical es https://a.com/",
            ),
            (
                canonical(answer(Some(404), None)),
                "su canonical es https://a.com/x, que responde 404",
            ),
            (
                canonical(answer(None, Some("timed out"))),
                "su canonical es https://a.com/x, que no responde: se agotó el tiempo de espera",
            ),
            (
                canonical(blocked()),
                "su canonical es https://a.com/x, bloqueada por robots.txt",
            ),
            (
                canonical(answer(None, None)),
                "su canonical es https://a.com/x, que no se ha pedido",
            ),
            (length(1, Some("A")), "1 carácter: A"),
            (length(5, Some("Title")), "5 caracteres: Title"),
            (length(200, None), "200 caracteres"),
            (repeated(Tag::Title, 2), "2 etiquetas <title>"),
            (repeated(Tag::Description, 2), "2 meta descriptions"),
            (repeated(Tag::Canonical, 3), "3 etiquetas canonical"),
            (repeated(Tag::H1, 2), "2 etiquetas <h1>"),
            (shared(1), "también en otra página: https://a.com/b"),
            (
                shared(4),
                "también en otras 4 páginas, por ejemplo https://a.com/b",
            ),
            (
                Detail::ImagesMissingAlt {
                    images_missing_alt: 1,
                    image_count: 1,
                },
                "1 de 1 imagen",
            ),
            (
                Detail::ImagesMissingAlt {
                    images_missing_alt: 2,
                    image_count: 7,
                },
                "2 de 7 imágenes",
            ),
            (
                Detail::MixedContent { mixed_content: 1 },
                "1 recurso por HTTP",
            ),
            (
                Detail::MixedContent { mixed_content: 2 },
                "2 recursos por HTTP",
            ),
            (Detail::Slow { response_ms: 2400 }, "2400 ms"),
            (
                Detail::Slow {
                    response_ms: 12_400,
                },
                "12.400 ms",
            ),
            (
                Detail::Deep { depth: 6 },
                "a 6 clics de la página de inicio",
            ),
            (
                Detail::NoSitemap { tried: path() },
                "se ha buscado en https://a.com/1, https://a.com/2",
            ),
        ] {
            assert_eq!(detail.phrase(Lang::Es), phrase);
        }
    }

    #[test]
    fn failures_in_spanish() {
        for (error, said) in [
            ("timed out", "se agotó el tiempo de espera"),
            (
                "connection failed: Connection refused (os error 111)",
                "el servidor rechazó la conexión",
            ),
            // The same thing on a Windows in another language.
            (
                "connection failed: Es konnte keine Verbindung hergestellt werden (os error 10061)",
                "el servidor rechazó la conexión",
            ),
            (
                "connection failed: failed to lookup address information: Name or service not known",
                "no se encontró el dominio",
            ),
            (
                "connection failed: invalid peer certificate: certificate expired: verification time…",
                "el certificado ha caducado",
            ),
            (
                "connection failed: invalid peer certificate: UnknownIssuer",
                "el certificado no es de confianza",
            ),
            (
                "request failed: connection closed before message completed",
                "el servidor cerró la conexión",
            ),
            // What is not known is not hidden.
            (
                "bad response body: corrupt deflate stream",
                "la respuesta llegó incompleta o dañada («corrupt deflate stream»)",
            ),
            ("something new", "falló la petición («something new»)"),
        ] {
            assert_eq!(failure(error, Lang::Es), said);
            assert_eq!(failure(error, Lang::En), error);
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
