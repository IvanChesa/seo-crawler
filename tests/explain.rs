//! `seo-crawler explain`, run as a user would.

use std::process::{Command, Output};

use seo_crawler::checks::RULES;
use seo_crawler::explanations::{Lang, explanation_for};

fn seo_crawler(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seo-crawler"))
        .args(args)
        .output()
        .expect("the program runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// Undo the line wrapping, to look for whole texts.
fn unwrapped(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn explains_every_rule() {
    for rule in RULES {
        let output = seo_crawler(&["explain", rule.code]);
        assert_eq!(output.status.code(), Some(0), "{}", rule.code);
        let text = unwrapped(&stdout(&output));
        let explanation = explanation_for(rule.code, Lang::En).unwrap();
        for part in [
            rule.title,
            rule.code,
            rule.severity.as_str(),
            explanation.meaning,
            explanation.why,
            explanation.fix,
        ] {
            assert!(
                text.contains(part),
                "{}: '{part}' not in: {text}",
                rule.code
            );
        }
    }
}

#[test]
fn without_a_rule_lists_them_all() {
    let output = seo_crawler(&["explain"]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    for rule in RULES {
        assert!(
            text.lines()
                .any(|line| line.split_whitespace().next() == Some(rule.code)
                    && line.ends_with(rule.title)),
            "{} is not listed",
            rule.code
        );
    }
}

#[test]
fn an_unknown_rule_is_an_error_with_a_suggestion() {
    let output = seo_crawler(&["explain", "broken-pages"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = stderr(&output);
    assert!(
        message.contains("no rule called 'broken-pages'"),
        "{message}"
    );
    assert!(message.contains("Did you mean 'broken-page'?"), "{message}");

    let output = seo_crawler(&["explain", "hreflang"]);
    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(!message.contains("Did you mean"), "{message}");
    assert!(message.contains("seo-crawler explain"), "{message}");
}

#[test]
fn a_crawl_still_needs_a_url() {
    let output = seo_crawler(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("<URL>"));
}
