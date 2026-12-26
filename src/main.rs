use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand, ValueEnum};
use regex::Regex;
use url::Url;

use crawlroad::NAME;
use crawlroad::checks::{self, Severity};
use crawlroad::config::Config;
use crawlroad::crawler::{self, Progress};
use crawlroad::explanations::Lang;
use crawlroad::report;

/// Crawl a website and report its SEO problems: broken links, redirect
/// chains, missing or duplicate titles, sitemap and robots.txt mistakes.
#[derive(Parser, Debug)]
#[command(name = NAME, version, about, max_term_width = 100)]
// `crawlroad <URL>` came first and stays as it was: a command cannot be
// mixed with the options of a crawl, and there is no `help` command.
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
#[command(disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Where to start, e.g. https://example.com
    #[arg(required = true)]
    url: Option<String>,

    /// Write report.html, pages.csv, links.csv, issues.csv and crawl.json to
    /// this folder
    #[arg(short, long, value_name = "DIR")]
    output: Option<PathBuf>,

    /// Requests in flight at the same time
    #[arg(short, long, default_value_t = 5, value_name = "N")]
    concurrency: usize,

    /// Minimum time between two requests to the same host, in milliseconds
    #[arg(long, default_value_t = 0, value_name = "MS")]
    delay: u64,

    /// Stop after this many internal URLs
    #[arg(long, default_value_t = 10_000, value_name = "N")]
    max_pages: usize,

    /// Do not go deeper than this many clicks from the start URL
    #[arg(long, value_name = "N")]
    max_depth: Option<u32>,

    /// Give up on a request after this many seconds
    #[arg(long, default_value_t = 20, value_name = "SECS")]
    timeout: u64,

    /// User-Agent header to send
    #[arg(long, value_name = "UA")]
    user_agent: Option<String>,

    /// Crawl URLs that robots.txt disallows, and ignore its crawl-delay
    #[arg(long)]
    ignore_robots: bool,

    /// Do not read the XML sitemaps
    #[arg(long)]
    no_sitemap: bool,

    /// Also request external links to find the broken ones
    #[arg(long)]
    check_external: bool,

    /// Treat subdomains (blog.example.com) as part of the site
    #[arg(long)]
    include_subdomains: bool,

    /// Only follow internal links matching this regex (repeatable)
    #[arg(long, value_name = "REGEX")]
    include: Vec<Regex>,

    /// Never follow internal links matching this regex (repeatable)
    #[arg(long, value_name = "REGEX")]
    exclude: Vec<Regex>,

    /// URLs shown per issue in the summary
    #[arg(long, default_value_t = 5, value_name = "N")]
    examples: usize,

    /// Exit with status 1 when issues of this level (or worse) are found
    #[arg(long, value_enum, value_name = "LEVEL")]
    fail_on: Option<FailOn>,

    /// Do not show progress while crawling
    #[arg(short, long)]
    quiet: bool,

    /// Language of report.html and of the summary. The CSV files and
    /// crawl.json do not change
    #[arg(long, value_parser = lang_parser(), default_value = "en", value_name = "LANG")]
    lang: Lang,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Say what a rule means, why it matters and how to fix it
    Explain {
        /// Code of the rule, e.g. broken-page. Without it, list every rule
        rule: Option<String>,

        /// Language of the explanation
        #[arg(long, value_parser = lang_parser(), default_value = "en", value_name = "LANG")]
        lang: Lang,
    },
}

fn lang_parser() -> impl TypedValueParser<Value = Lang> {
    PossibleValuesParser::new(Lang::ALL.iter().map(|lang| lang.code()))
        .map(|code| Lang::from_code(&code).expect("only the codes of Lang::ALL are accepted"))
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FailOn {
    Error,
    Warning,
    Notice,
}

impl FailOn {
    fn threshold(self) -> Severity {
        match self {
            FailOn::Error => Severity::Error,
            FailOn::Warning => Severity::Warning,
            FailOn::Notice => Severity::Notice,
        }
    }
}

fn parse_seed(input: &str) -> Result<Url> {
    let input = input.trim();
    let with_scheme = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&with_scheme).with_context(|| format!("'{input}' is not a valid URL"))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        bail!("'{input}' is not an http(s) URL");
    }
    Ok(url)
}

/// One line that keeps rewriting itself while the crawl runs.
fn progress_line(progress: &Progress, lang: Lang) -> String {
    const WIDTH: usize = 78;
    let status = match (progress.page.status, progress.page.blocked_by_robots) {
        (Some(status), _) => status.to_string(),
        (None, true) => "blk".into(),
        (None, false) => "err".into(),
    };
    let head = format!(
        "{}  {status} ",
        report::progress(progress.done, progress.queued, lang)
    );
    let room = WIDTH.saturating_sub(head.chars().count());
    let url: String = progress.page.url.chars().take(room).collect();
    format!("\r{:<WIDTH$}", format!("{head}{url}"))
}

fn explain(rule: Option<&str>, lang: Lang) -> Result<ExitCode> {
    let Some(code) = rule else {
        report::print_rules(lang);
        return Ok(ExitCode::SUCCESS);
    };
    let Some(rule) = checks::rule_for(code) else {
        let similar: Vec<String> = checks::similar_rules(code)
            .iter()
            .map(|rule| format!("'{}'", rule.code))
            .collect();
        let hint = match similar.split_last() {
            None => String::new(),
            Some((only, [])) => format!(" Did you mean {only}?"),
            Some((last, rest)) => format!(" Did you mean {} or {last}?", rest.join(", ")),
        };
        bail!(
            "there is no rule called '{code}'.{hint}\n\
             Run '{NAME} explain' to see every rule."
        );
    };
    report::print_explanation(rule, lang);
    Ok(ExitCode::SUCCESS)
}

async fn run(cli: Cli) -> Result<ExitCode> {
    if let Some(Command::Explain { rule, lang }) = &cli.command {
        return explain(rule.as_deref(), *lang);
    }
    let url = cli.url.as_deref().context("the URL is missing")?;
    let mut cfg = Config::new(parse_seed(url)?);
    cfg.concurrency = cli.concurrency.max(1);
    cfg.delay = Duration::from_millis(cli.delay);
    cfg.max_pages = cli.max_pages;
    cfg.max_depth = cli.max_depth;
    cfg.timeout = Duration::from_secs(cli.timeout.max(1));
    if let Some(user_agent) = cli.user_agent {
        cfg.user_agent = user_agent;
    }
    cfg.respect_robots = !cli.ignore_robots;
    cfg.use_sitemaps = !cli.no_sitemap;
    cfg.check_external = cli.check_external;
    cfg.include_subdomains = cli.include_subdomains;
    cfg.include = cli.include;
    cfg.exclude = cli.exclude;

    let show_progress = !cli.quiet && std::io::stderr().is_terminal();
    let stop = async {
        // If the signal handler cannot be installed, never stop early.
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    let crawl = crawler::crawl(cfg, stop, |progress| {
        if show_progress {
            let mut err = std::io::stderr().lock();
            let _ = err.write_all(progress_line(&progress, cli.lang).as_bytes());
            let _ = err.flush();
        }
    })
    .await?;
    if show_progress {
        eprint!("\r{:<78}\r", "");
    }

    let issues = checks::analyze(&crawl);
    report::print_summary(&crawl, &issues, cli.examples, cli.lang);
    if let Some(dir) = &cli.output {
        report::write_files(dir, &crawl, &issues, cli.lang)?;
    }
    report::print_output(cli.output.as_deref(), cli.lang);

    let failed = cli.fail_on.is_some_and(|level| {
        issues
            .iter()
            .any(|issue| issue.severity <= level.threshold())
    });
    Ok(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{NAME}: {error:#}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn explain_does_not_get_in_the_way_of_a_crawl() {
        let parse = |args: &str| Cli::try_parse_from(format!("{NAME} {args}").split(' '));

        let cli = parse("example.com --output explain --include explain -q").unwrap();
        assert!(cli.command.is_none());
        assert_eq!(cli.url.as_deref(), Some("example.com"));
        assert_eq!(cli.output, Some(PathBuf::from("explain")));

        // A host called "help" or "explain" can still be crawled.
        assert_eq!(parse("help").unwrap().url.as_deref(), Some("help"));
        for args in ["https://explain", "-- explain"] {
            let cli = parse(args).unwrap();
            assert!(cli.command.is_none(), "{args}");
        }

        // One thing or the other.
        for args in ["--quiet", "example.com explain", "--quiet explain noindex"] {
            assert!(parse(args).is_err(), "{args}");
        }
    }

    #[test]
    fn the_language_is_english_unless_asked() {
        let lang = |args: &str| {
            let cli = Cli::try_parse_from(format!("{NAME} {args}").split(' ')).ok()?;
            Some(match cli.command {
                Some(Command::Explain { lang, .. }) => lang,
                None => cli.lang,
            })
        };
        assert_eq!(lang("example.com"), Some(Lang::En));
        assert_eq!(lang("example.com --lang es"), Some(Lang::Es));
        assert_eq!(lang("explain noindex"), Some(Lang::En));
        assert_eq!(lang("explain noindex --lang es"), Some(Lang::Es));
        assert_eq!(lang("explain --lang es"), Some(Lang::Es));
        assert_eq!(lang("example.com --lang fr"), None);
    }

    #[test]
    fn seed_gets_https_by_default() {
        assert_eq!(
            parse_seed("example.com").unwrap().as_str(),
            "https://example.com/"
        );
        assert_eq!(
            parse_seed(" http://example.com/a ").unwrap().as_str(),
            "http://example.com/a"
        );
        assert!(parse_seed("ftp://example.com").is_err());
        assert!(parse_seed("").is_err());
    }
}
