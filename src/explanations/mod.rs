//! What each rule means, why it matters and how to fix it: the texts behind
//! `crawlroad explain` and the reports.
//!
//! There is one table per language, one file each. To add a language: a file
//! with its table and the titles of the rules, a variant in [`Lang`] and its
//! entry in [`Lang::ALL`]. The tests below then fail until every rule has its
//! title and its three texts, and the compiler asks for the rest: the phrases
//! of [`crate::detail`], the summary on screen and the words of the HTML
//! report.
//!
//! Only what people read changes with the language. The CSV files and
//! `crawl.json` are data, and are the same in all of them.

use crate::checks::Rule;

mod en;
mod es;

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

/// A language that people can read the results in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    pub const ALL: &'static [Lang] = &[Lang::En, Lang::Es];

    /// Its language tag: `en`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.iter().copied().find(|lang| lang.code() == code)
    }

    /// A whole number as it is written in this language. English does without
    /// separators: that is how `issues.csv` has always had them.
    pub(crate) fn number(self, n: impl TryInto<u64>) -> String {
        let digits = n.try_into().unwrap_or(u64::MAX).to_string();
        match self {
            // Spanish groups the digits from five on: 1234, 12.345.
            Lang::Es if digits.len() > 4 => {
                let mut grouped = String::new();
                for (i, digit) in digits.chars().enumerate() {
                    if i > 0 && (digits.len() - i).is_multiple_of(3) {
                        grouped.push('.');
                    }
                    grouped.push(digit);
                }
                grouped
            }
            _ => digits,
        }
    }

    /// `number`, already written with a decimal point, as it is written in
    /// this language.
    pub(crate) fn decimal(self, number: String) -> String {
        match self {
            Lang::En => number,
            Lang::Es => number.replace('.', ","),
        }
    }

    fn texts(self) -> &'static [(&'static str, Explanation)] {
        match self {
            Lang::En => en::TEXTS,
            Lang::Es => es::TEXTS,
        }
    }
}

/// The title of `rule` in `lang`. The English ones are in
/// [`crate::checks::RULES`].
pub fn title_for(rule: &Rule, lang: Lang) -> &'static str {
    let titles = match lang {
        Lang::En => return rule.title,
        Lang::Es => es::TITLES,
    };
    titles
        .iter()
        .find(|(code, _)| *code == rule.code)
        .map_or(rule.title, |(_, title)| title)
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

    /// Every rule has its title, in the same order as the rules.
    #[test]
    fn every_rule_has_its_title_in_spanish() {
        let rules: Vec<_> = RULES.iter().map(|rule| rule.code).collect();
        let titled: Vec<_> = es::TITLES.iter().map(|(code, _)| *code).collect();
        assert_eq!(titled, rules);
        // The titles quote the limits too: the same ones in both languages.
        let digits = |text: &str| -> Vec<String> {
            text.split(|c: char| !c.is_ascii_digit())
                .filter(|number| !number.is_empty())
                .map(String::from)
                .collect()
        };
        for rule in RULES {
            let title = title_for(rule, Lang::Es);
            assert!(!title.trim().is_empty(), "{}: empty", rule.code);
            assert_ne!(title, rule.title, "{}: in English", rule.code);
            assert_eq!(digits(title), digits(rule.title), "{}", rule.code);
            assert_eq!(title_for(rule, Lang::En), rule.title);
        }
    }

    #[test]
    fn numbers_are_written_as_in_each_language() {
        for (n, en, es) in [
            (0, "0", "0"),
            (1234, "1234", "1234"),
            (12345, "12345", "12.345"),
            (100_000, "100000", "100.000"),
            (1_234_567, "1234567", "1.234.567"),
        ] {
            assert_eq!(Lang::En.number(n as usize), en);
            assert_eq!(Lang::Es.number(n as usize), es);
        }
        assert_eq!(Lang::En.decimal("9.4".into()), "9.4");
        assert_eq!(Lang::Es.decimal("9.4".into()), "9,4");
    }

    #[test]
    fn languages_are_found_by_their_code() {
        for &lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("xx"), None);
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
