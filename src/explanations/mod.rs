//! What each rule means, why it matters and how to fix it: the texts behind
//! `seo-crawler explain` and the reports.
//!
//! There is one table per language, one file each. To add a language: a file
//! with its table, a variant in [`Lang`] and its entry in [`Lang::ALL`]. The
//! tests below then fail until every rule has its three texts, and the
//! compiler asks for the rest: the phrases of [`crate::detail`] and the words
//! of the HTML report.

mod en;

/// The three texts of a rule.
///
/// They are plain text, except that code (tags, URLs, headers) goes between
/// backticks, so that a report can style it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Explanation {
    /// What the crawler found.
    pub meaning: &'static str,
    /// What it does to visitors and search engines.
    pub why: &'static str,
    /// What to do about it.
    pub fix: &'static str,
}

/// A language the explanations are written in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
}

impl Lang {
    pub const ALL: &'static [Lang] = &[Lang::En];

    /// Its language tag: `en`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
        }
    }

    fn texts(self) -> &'static [(&'static str, Explanation)] {
        match self {
            Lang::En => en::TEXTS,
        }
    }
}

/// The explanation of the rule called `code`. There is one for every rule in
/// [`crate::checks::RULES`]; `None` means there is no such rule.
pub fn explanation_for(code: &str, lang: Lang) -> Option<&'static Explanation> {
    lang.texts()
        .iter()
        .find(|(rule, _)| *rule == code)
        .map(|(_, explanation)| explanation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{
        DEEP_CLICKS, DESCRIPTION_MAX, DESCRIPTION_MIN, RULES, SLOW_MS, TITLE_MAX, TITLE_MIN,
    };

    #[test]
    fn every_rule_has_its_three_texts() {
        for &lang in Lang::ALL {
            for rule in RULES {
                let texts = explanation_for(rule.code, lang)
                    .unwrap_or_else(|| panic!("{} has no explanation in {lang:?}", rule.code));
                for (name, text) in [
                    ("meaning", texts.meaning),
                    ("why", texts.why),
                    ("fix", texts.fix),
                ] {
                    let place = format!("{} / {name} / {lang:?}", rule.code);
                    assert!(!text.trim().is_empty(), "{place}: empty");
                    assert!(text.ends_with('.'), "{place}: not a full sentence");
                    // A slip in a string that spans several lines.
                    assert!(!text.contains("  "), "{place}: double space");
                    assert!(!text.contains('\n'), "{place}: line break");
                    assert!(
                        text.matches('`').count().is_multiple_of(2),
                        "{place}: backtick without its pair"
                    );
                }
            }
        }
    }

    /// Same rules, same order: no leftovers from a rule that was renamed.
    #[test]
    fn explanations_follow_the_rules() {
        let rules: Vec<_> = RULES.iter().map(|rule| rule.code).collect();
        for &lang in Lang::ALL {
            let explained: Vec<_> = lang.texts().iter().map(|(code, _)| *code).collect();
            assert_eq!(explained, rules, "{lang:?}");
        }
    }

    /// The texts quote the limits. If a limit changes, so must its text.
    #[test]
    fn limits_match_the_checks() {
        let title = [TITLE_MIN, TITLE_MAX];
        let description = [DESCRIPTION_MIN, DESCRIPTION_MAX];
        for &lang in Lang::ALL {
            let texts = |code| explanation_for(code, lang).unwrap();
            for (text, numbers) in [
                (texts("missing-title").fix, &title[..]),
                (texts("title-too-long").meaning, &title[1..]),
                (texts("title-too-short").meaning, &title[..1]),
                (texts("missing-description").fix, &description[..]),
                (texts("description-too-long").meaning, &description[1..]),
                (texts("description-too-long").fix, &description[1..]),
                (texts("description-too-short").meaning, &description[..1]),
                (texts("slow-response").meaning, &[SLOW_MS as usize / 1000]),
                (texts("deep-page").meaning, &[DEEP_CLICKS as usize]),
            ] {
                let quoted: Vec<usize> = text
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|number| number.parse().ok())
                    .collect();
                assert_eq!(quoted, numbers, "{lang:?}: {text}");
            }
        }
    }

    #[test]
    fn unknown_rules_have_no_explanation() {
        assert_eq!(explanation_for("no-such-rule", Lang::En), None);
    }
}
