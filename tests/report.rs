//! `--output`, end to end: what the files say about a site that behaves, one
//! that tries to break them and one that asks for a password.

mod common;

use std::collections::HashMap;
use std::fs;
use std::future::pending;
use std::path::PathBuf;
use std::process::{Command, Output};

use common::{Reply, Site, html, serve};
use crawlroad::checks::analyze;
use crawlroad::config::Config;
use crawlroad::crawler::crawl;
use crawlroad::explanations::Lang;
use crawlroad::report::write_files;
use serde_json::Value;
use url::Url;

/// The folder of one test, inside `target`.
fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// Run the program as a user would and give back what it prints and the
/// files it writes, by name.
async fn crawl_to(name: &str, args: &[&str]) -> (Output, HashMap<String, String>) {
    let dir = folder(name);
    let _ = fs::remove_dir_all(&dir);
    let mut command = Command::new(env!("CARGO_BIN_EXE_crawlroad"));
    command.args(args).arg("--output").arg(&dir);
    // The site is served by this same process: it must not wait here.
    let output = tokio::task::spawn_blocking(move || command.output().expect("the program runs"))
        .await
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().into_string().unwrap(),
                fs::read_to_string(entry.path()).unwrap(),
            )
        })
        .collect();
    (output, files)
}

const DATA_START: &str = r#"<script type="application/json" id="report-data">"#;

/// The data block, as a browser would find it: up to the first `</script`.
fn data_block(report: &str) -> &str {
    let start = report.find(DATA_START).expect("the data block") + DATA_START.len();
    let end = start
        + report[start..]
            .to_ascii_lowercase()
            .find("</script")
            .unwrap();
    &report[start..end]
}

fn data(report: &str) -> Value {
    serde_json::from_str(data_block(report)).expect("the data block is JSON")
}

fn row<'a>(data: &'a Value, url: &str) -> &'a Value {
    data["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|page| page["u"] == url)
        .unwrap_or_else(|| panic!("{url} is not in the report"))
}

async fn small_site() -> Site {
    serve(|addr| {
        HashMap::from([
            (
                "/",
                html(
                    "Home page of the small site",
                    "",
                    r#"<a href="/a">The page A</a> <a href="/a">Again</a> <a href="/old">Old</a>
                       <a href="/gone">Gone</a> <a href="/">Home</a>"#,
                ),
            ),
            (
                "/a",
                html(
                    "The page A of the small site",
                    "",
                    r#"<a href="/deep">Deep</a>"#,
                ),
            ),
            ("/deep", html("Two clicks from the start", "", "")),
            ("/old", Reply::Redirect(301, "/new")),
            ("/new", html("Only reached through a redirect", "", "")),
            (
                "/robots.txt",
                Reply::Body(
                    "text/plain",
                    format!("User-agent: *\nDisallow:\n\nSitemap: http://{addr}/none.xml\n"),
                ),
            ),
        ])
    })
    .await
}

#[tokio::test]
async fn output_has_the_report_and_the_data() {
    let site = small_site().await;
    let (output, files) = crawl_to("small", &[&site.url("/"), "--delay", "1"]).await;
    let mut names: Vec<_> = files.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "crawl.json",
            "issues.csv",
            "links.csv",
            "pages.csv",
            "report.html"
        ]
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("report.html"));

    let report = &files["report.html"];
    let data = data(report);
    let json: Value = serde_json::from_str(&files["crawl.json"]).unwrap();

    // Nothing left to fill in, and only this page's own scripts can run.
    assert!(!report.contains("{{"));
    let nonce = report.split("script-src 'nonce-").nth(1).unwrap();
    let nonce = nonce.split('\'').next().unwrap();
    assert_eq!(
        report.matches("<script").count(),
        1 + report
            .matches(&format!("<script nonce=\"{nonce}\">"))
            .count()
    );

    // The name: as an identifier in the data, as a brand in the report.
    assert_eq!(json["tool"], "crawlroad");
    assert_eq!(data["tool"], "Crawlroad");
    assert!(report.contains("<title>Crawlroad</title>"));

    // The start time, the settings and the command, in both files.
    let started = json["crawl"]["started"].as_str().unwrap();
    assert!(
        started.len() == 25 && started.as_bytes()[10] == b'T',
        "{started}"
    );
    assert_eq!(json["crawl"]["settings"]["delay_ms"], 1);
    assert_eq!(json["crawl"]["settings"]["include"], Value::Array(vec![]));
    assert_eq!(
        json["crawl"]["command"],
        format!("crawlroad {} --delay 1 --output report", site.url("/"))
    );
    for key in ["started", "settings", "command"] {
        assert_eq!(data[key], json["crawl"][key], "{key}");
    }
    assert_eq!(data["summary"], json["summary"]);
    assert_eq!(
        data["issues"].as_array().unwrap().len(),
        json["issues"].as_array().unwrap().len()
    );

    // Who links to whom: other pages, once each.
    let position = |path: &str| {
        let url = site.url(path);
        let pages = data["pages"].as_array().unwrap();
        pages.iter().position(|page| page["u"] == url).unwrap()
    };
    let home = position("/");
    let a = row(&data, &site.url("/a"));
    assert_eq!(a["n"], 1);
    assert_eq!(a["in"], serde_json::json!([[home, "The page A", 0, 0]]));
    assert_eq!(row(&data, &site.url("/")).get("n"), None);
    // The way from the start, also through a redirect.
    assert_eq!(row(&data, &site.url("/deep"))["via"], position("/a"));
    assert_eq!(row(&data, &site.url("/old"))["r"], position("/new"));
    assert_eq!(row(&data, &site.url("/new"))["via"], position("/old"));

    // The detail of an issue, in pieces: the page that links to the broken
    // one is a page, not text.
    let gone = json["issues"]
        .as_array()
        .unwrap()
        .iter()
        .position(|issue| issue["code"] == "broken-page")
        .unwrap();
    let pieces = data["issues"][gone][2].as_array().unwrap();
    assert!(pieces.contains(&Value::from(home)), "{pieces:?}");
    // In crawl.json: the sentence as always, and the facts next to it.
    let issue = &json["issues"][gone];
    assert_eq!(
        issue["detail"],
        format!("404; linked from 1 page, e.g. {}", site.url("/"))
    );
    assert!(issue["data"].to_string().contains(&site.url("/")));

    // The site is on this computer, so plain HTTP is not a problem.
    assert!(!files["issues.csv"].contains("http-page"));
}

/// A page can say anything in its title, its links and its headers. None of
/// it may run in the report or break it.
#[tokio::test]
async fn a_hostile_page_cannot_get_out_of_the_data() {
    const TITLE: &str =
        "</script><script>alert('title')</script><!--<script> \u{2028}\u{2029} \"' \\ & {{script}}";
    const ENCODED: &str = "&lt;/script&gt;&lt;script&gt;alert('title')&lt;/script&gt;&lt;!--&lt;script&gt; \u{2028}\u{2029} &quot;' \\ &amp;amp; {{script}}";
    let title = ENCODED.replace("&amp;amp;", "&amp;");
    let site = serve(|_| {
        HashMap::from([
            (
                "/",
                Reply::Raw(
                    "200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
                     X-Robots-Tag: noindex, </script><img src=x onerror=alert(1)>"
                        .into(),
                    format!(
                        r#"<!doctype html><html lang='"><img src=x onerror=alert(2)>'><head><title>{title}</title>
                        <meta name="description" content="{title}">
                        <meta name="robots" content="index</script><script>alert(3)">
                        <link rel="canonical" href="javascript:alert('canonical')">
                        </head><body><h1>{title}</h1>
                        <a href="javascript:alert(document.domain)">run</a>
                        <a href="data:text/html,<script>alert(4)</script>">data</a>
                        <a href="/x?q=</script><script>alert(5)</script>&a='&quot;">{title}</a>
                        <a href="/jump">jump</a>
                        </body></html>"#
                    ),
                ),
            ),
            (
                "/jump",
                Reply::Redirect(302, "javascript:alert('redirect')"),
            ),
        ])
    })
    .await;
    let (_, files) = crawl_to(
        "hostile",
        &[&site.url("/"), "--user-agent", "x</script><!--"],
    )
    .await;
    let report = &files["report.html"];

    // The page has the elements it always has, and the data none.
    assert_eq!(report.matches("<script").count(), 3);
    assert_eq!(report.matches("</script").count(), 3);
    assert_eq!(report.matches("<!--").count(), 1);
    let block = data_block(report);
    assert!(!block.contains(['<', '>', '&', '\u{2028}', '\u{2029}']));

    // Nothing was lost on the way: the texts are there, word for word.
    let data = data(report);
    let home = row(&data, &site.url("/"));
    let said = TITLE.split_whitespace().collect::<Vec<_>>().join(" ");
    let read = home["h"]["t"].as_str().unwrap();
    assert_eq!(read.split_whitespace().collect::<Vec<_>>().join(" "), said);
    assert!(home["xr"].as_str().unwrap().contains("</script><img"));
    assert_eq!(data["settings"]["user_agent"], "x</script><!--");

    // Scripts are not addresses: none is a URL of the crawl.
    for page in data["pages"].as_array().unwrap() {
        assert!(page["u"].as_str().unwrap().starts_with("http"), "{page}");
    }
}

/// The report is handed to other people: it must not have the password of
/// the site nor anything of the computer it was written on.
#[tokio::test]
async fn files_do_not_have_passwords_nor_paths() {
    let other = serve(|_| HashMap::from([("/", html("Somebody else's site", "", ""))])).await;
    let link = format!("http://localhost:{}/", other.addr.port());
    let body = format!(r#"<a href="/a">A</a> <a href="{link}">Other</a>"#);
    let site = serve(move |addr| {
        HashMap::from([
            ("/", html("A site behind a password", "", &body)),
            ("/a", html("A page behind a password", "", "")),
            (
                "/robots.txt",
                Reply::Body(
                    "text/plain",
                    format!("Sitemap: http://map:t0psecret@{addr}/sitemap.xml\n"),
                ),
            ),
            (
                "/sitemap.xml",
                Reply::Body("application/xml", "<urlset></urlset>".into()),
            ),
        ])
    })
    .await;
    let seed = format!("http://hidden-user:s3cr%40t-word@{}/", site.addr);
    let (output, files) = crawl_to("password", &[&seed, "--check-external"]).await;

    // The site got them, and only the site.
    let sent = site.authorizations();
    assert!(sent.len() >= 4);
    assert!(
        sent.iter()
            .all(|sent| sent.as_deref() == Some("Basic aGlkZGVuLXVzZXI6czNjckB0LXdvcmQ=")),
        "{sent:?}"
    );
    assert!(other.hits("/") > 0);
    assert!(other.authorizations().iter().all(Option::is_none));

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    let places = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()));
    let folder = folder("password");
    let folder = folder.to_str().unwrap();
    for (name, text) in places.chain([("screen", printed.as_str())]) {
        for secret in [
            "hidden-user",
            "s3cr@t",
            "s3cr%40t",
            "t0psecret",
            "aGlkZGVuLXVz",
        ] {
            assert!(!text.contains(secret), "{name} has {secret}");
        }
        // The screen does say where the files are.
        if name != "screen" {
            assert!(!text.contains(folder), "{name} has the folder");
            assert!(
                !text.contains(&folder.replace('\\', "\\\\")),
                "{name} has the folder"
            );
        }
    }
    let json: Value = serde_json::from_str(&files["crawl.json"]).unwrap();
    assert_eq!(json["crawl"]["settings"]["credentials"], true);
}

/// One crawl, written in two languages: only the report changes. The CSV
/// files and `crawl.json` are data that other programs read.
#[tokio::test]
async fn the_data_does_not_depend_on_the_language() {
    let site = small_site().await;
    let cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    let crawl = crawl(cfg, pending(), |_| {}).await.unwrap();
    let issues = analyze(&crawl);
    let write = |name: &str, lang| {
        let dir = folder(name);
        let _ = fs::remove_dir_all(&dir);
        write_files(&dir, &crawl, &issues, lang).unwrap();
        move |file: &str| fs::read_to_string(dir.join(file)).unwrap()
    };
    let english = write("same-data-en", Lang::En);
    let spanish = write("same-data-es", Lang::Es);
    for file in ["pages.csv", "links.csv", "issues.csv", "crawl.json"] {
        assert!(english(file) == spanish(file), "{file} is different");
    }
    assert_ne!(english("report.html"), spanish("report.html"));
}

#[tokio::test]
async fn a_report_in_spanish() {
    let site = small_site().await;
    let (output, files) = crawl_to("spanish", &[&site.url("/"), "--lang", "es"]).await;
    let report = &files["report.html"];
    assert!(report.contains("<html lang=\"es\">"));
    let data = data(report);

    // The command writes this same report again. In crawl.json, which is the
    // same in every language, it does not say which one.
    let command = format!("crawlroad {} --output report", site.url("/"));
    assert_eq!(data["command"], format!("{command} --lang es"));
    let json: Value = serde_json::from_str(&files["crawl.json"]).unwrap();
    assert_eq!(json["crawl"]["command"], command);

    // The title of a rule, its explanation and what was found.
    let rules = data["rules"].as_array().unwrap();
    let broken = rules.iter().find(|rule| rule[0] == "broken-page").unwrap();
    assert_eq!(broken[2], "URL interna que responde con un error 4xx o 5xx");
    assert!(broken[5].as_str().unwrap().contains("redirige la URL"));
    let found = data["issues"].as_array().unwrap();
    assert!(
        found
            .iter()
            .any(|issue| issue[2][0] == "responde 404; enlazada desde 1 página: "),
        "{found:?}"
    );

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    for words in ["URL rastreadas", "ERRORES", "Informe completo en"] {
        assert!(printed.contains(words), "'{words}' not in: {printed}");
    }
    assert!(!printed.contains("ERRORS") && !printed.contains("linked from"));
}
