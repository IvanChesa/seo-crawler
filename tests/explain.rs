//! `crawlroad explain`, run as a user would.

use std::process::{Command, Output};

use crawlroad::checks::RULES;
use crawlroad::explanations::{Lang, explanation_for, title_for};

fn crawlroad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crawlroad"))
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
        let output = crawlroad(&["explain", rule.code]);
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
    let output = crawlroad(&["explain"]);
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
    let output = crawlroad(&["explain", "broken-pages"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = stderr(&output);
    assert!(
        message.contains("no rule called 'broken-pages'"),
        "{message}"
    );
    assert!(message.contains("Did you mean 'broken-page'?"), "{message}");

    let output = crawlroad(&["explain", "hreflang"]);
    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(!message.contains("Did you mean"), "{message}");
    assert!(message.contains("crawlroad explain"), "{message}");
}

#[test]
fn a_crawl_still_needs_a_url() {
    let output = crawlroad(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("<URL>"));
}

#[test]
fn explains_every_rule_in_spanish() {
    for rule in RULES {
        let output = crawlroad(&["explain", rule.code, "--lang", "es"]);
        assert_eq!(output.status.code(), Some(0), "{}", rule.code);
        let text = unwrapped(&stdout(&output));
        let explanation = explanation_for(rule.code, Lang::Es).unwrap();
        for part in [
            title_for(rule, Lang::Es),
            rule.code,
            "Qué significa",
            explanation.meaning,
            "Por qué importa",
            explanation.why,
            "Cómo se arregla",
            explanation.fix,
        ] {
            assert!(
                text.contains(part),
                "{}: '{part}' not in: {text}",
                rule.code
            );
        }
        assert!(!text.contains(rule.title), "{}: in English", rule.code);
    }

    let list = stdout(&crawlroad(&["explain", "--lang", "es"]));
    for part in ["ERRORES", "AVISOS", "NOTAS", "Página sin <title>"] {
        assert!(list.contains(part), "'{part}' not in: {list}");
    }

    // Error messages are in English in every language.
    let message = stderr(&crawlroad(&["explain", "broken-pages", "--lang", "es"]));
    assert!(message.contains("Did you mean 'broken-page'?"), "{message}");
}
