//! What the program says on screen, in each language: the summary of a crawl
//! and `explain`. Error messages and `--help` are always in English.

use std::path::Path;

use crate::NAME;
use crate::checks::Severity;
use crate::explanations::Lang;

/// A noun, for one and for any other number.
pub(super) struct Noun(&'static str, &'static str);

impl Noun {
    pub(super) fn count(&self, n: usize, lang: Lang) -> String {
        let noun = if n == 1 { self.0 } else { self.1 };
        format!("{} {noun}", lang.number(n))
    }
}

pub(super) struct Words {
    // The labels of the summary: 19 characters at most.
    pub urls_crawled: &'static str,
    pub html_pages: &'static str,
    pub redirects: &'static str,
    pub client_errors: &'static str,
    pub server_errors: &'static str,
    pub failed_requests: &'static str,
    pub blocked: &'static str,
    pub external_urls: &'static str,
    // Their values.
    /// "312 in 9.4 s"
    pub in_time: &'static str,
    pub indexable: Noun,
    pub robots_failed: &'static str,
    pub no_sitemap: &'static str,
    pub files: Noun,
    pub urls: Noun,
    pub interrupted: &'static str,
    pub truncated: &'static str,
    // What was found.
    headings: [&'static str; 3],
    pub errors: Noun,
    pub warnings: Noun,
    pub notices: Noun,
    pub no_issues: &'static str,
    // An explanation.
    pub meaning: &'static str,
    pub why: &'static str,
    pub fix: &'static str,
}

const ENGLISH: Words = Words {
    urls_crawled: "URLs crawled",
    html_pages: "HTML pages",
    redirects: "Redirects (3xx)",
    client_errors: "Client errors (4xx)",
    server_errors: "Server errors (5xx)",
    failed_requests: "Failed requests",
    blocked: "Blocked by robots",
    external_urls: "External URLs",
    in_time: "in",
    indexable: Noun("indexable", "indexable"),
    robots_failed: "could not be fetched",
    no_sitemap: "not found",
    files: Noun("file", "files"),
    urls: Noun("URL", "URLs"),
    interrupted: "Stopped before the end: the figures below are partial.",
    truncated: "The page limit was reached: raise --max-pages to crawl the whole site.",
    headings: ["ERRORS", "WARNINGS", "NOTICES"],
    errors: Noun("error", "errors"),
    warnings: Noun("warning", "warnings"),
    notices: Noun("notice", "notices"),
    no_issues: "No issues found.",
    meaning: "What it means",
    why: "Why it matters",
    fix: "How to fix it",
};

const SPANISH: Words = Words {
    urls_crawled: "URL rastreadas",
    html_pages: "Páginas HTML",
    redirects: "Redirecciones (3xx)",
    client_errors: "Errores 4xx",
    server_errors: "Errores 5xx",
    failed_requests: "Sin respuesta",
    blocked: "Bloqueadas (robots)",
    external_urls: "URL externas",
    in_time: "en",
    indexable: Noun("indexable", "indexables"),
    robots_failed: "sin respuesta",
    no_sitemap: "no encontrado",
    files: Noun("archivo", "archivos"),
    urls: Noun("URL", "URL"),
    interrupted: "El rastreo se detuvo antes de terminar: las cifras son parciales.",
    truncated: "Se alcanzó el límite de URL: sube --max-pages para rastrear la web entera.",
    headings: ["ERRORES", "AVISOS", "NOTAS"],
    errors: Noun("error", "errores"),
    warnings: Noun("aviso", "avisos"),
    notices: Noun("nota", "notas"),
    no_issues: "No se ha encontrado ningún problema.",
    meaning: "Qué significa",
    why: "Por qué importa",
    fix: "Cómo se arregla",
};

impl Words {
    pub(super) fn of(lang: Lang) -> &'static Words {
        match lang {
            Lang::En => &ENGLISH,
            Lang::Es => &SPANISH,
        }
    }

    pub(super) fn heading(&self, severity: Severity) -> &'static str {
        self.headings[severity as usize]
    }

    pub(super) fn severity(&self, severity: Severity) -> &'static str {
        match severity {
            Severity::Error => self.errors.0,
            Severity::Warning => self.warnings.0,
            Severity::Notice => self.notices.0,
        }
    }
}

pub(super) fn crawl_delay(seconds: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!(" (asks for {seconds} s between requests)"),
        Lang::Es => format!(" (pide {seconds} s entre peticiones)"),
    }
}

/// What follows "… " when not every URL is shown.
pub(super) fn and_more(n: usize, lang: Lang) -> String {
    match lang {
        Lang::En => format!("and {n} more"),
        Lang::Es => format!("y {} más", lang.number(n)),
    }
}

pub(super) fn explain_hint(lang: Lang) -> String {
    match lang {
        Lang::En => {
            format!("Run '{NAME} explain <RULE>' to see what one means and how to fix it.")
        }
        Lang::Es => format!(
            "Ejecuta '{NAME} explain <REGLA> --lang es' para ver qué significa una y cómo se \
             arregla."
        ),
    }
}

/// Where the files are or, without a folder, how to get them.
pub(super) fn output(dir: Option<&Path>, lang: Lang) -> String {
    match (dir.map(Path::display), lang) {
        (Some(dir), Lang::En) => format!(
            "Full report in {dir}: open report.html (pages.csv, links.csv, issues.csv and \
             crawl.json have the data)"
        ),
        (Some(dir), Lang::Es) => format!(
            "Informe completo en {dir}: abre report.html (los datos están en pages.csv, \
             links.csv, issues.csv y crawl.json)"
        ),
        (None, Lang::En) => {
            "Add --output DIR to save the full report as HTML, CSV and JSON.".into()
        }
        (None, Lang::Es) => {
            "Añade --output CARPETA para guardar el informe completo en HTML, CSV y JSON.".into()
        }
    }
}

/// How the crawl is going: what is done and what is waiting.
pub fn progress(done: usize, queued: usize, lang: Lang) -> String {
    match lang {
        Lang::En => format!("{done:>6} done {queued:>6} queued"),
        Lang::Es => format!("{done:>6} hechas {queued:>6} en cola"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values of the summary start at column 20.
    #[test]
    fn labels_fit_in_their_column() {
        for &lang in Lang::ALL {
            let words = Words::of(lang);
            for label in [
                words.urls_crawled,
                words.html_pages,
                words.redirects,
                words.client_errors,
                words.server_errors,
                words.failed_requests,
                words.blocked,
                words.external_urls,
            ] {
                assert!(label.chars().count() < 20, "{lang:?}: {label}");
            }
        }
    }

    #[test]
    fn nouns_agree_with_their_number() {
        let words = Words::of(Lang::Es);
        assert_eq!(words.errors.count(1, Lang::Es), "1 error");
        assert_eq!(words.errors.count(0, Lang::Es), "0 errores");
        assert_eq!(words.urls.count(12_345, Lang::Es), "12.345 URL");
        assert_eq!(words.heading(Severity::Notice), "NOTAS");
        assert_eq!(words.severity(Severity::Warning), "aviso");
    }
}
