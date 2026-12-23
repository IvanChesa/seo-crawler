//! English texts. Same order as [`crate::checks::RULES`].

use super::Explanation;

pub(super) const TEXTS: &[(&str, Explanation)] = &[
    (
        "broken-page",
        Explanation {
            meaning: "A URL of this site answers with an error instead of content. A 404 or 410 \
                means there is nothing at that address, a 401 or 403 that access is refused, and \
                a 5xx that the server failed.",
            why: "Visitors who follow a link to it reach a dead end, and search engines remove \
                pages that keep answering with errors. Links that point to it are wasted.",
            fix: "If the page has moved, redirect the old URL to the new one with a 301 and \
                update the links. If it is gone for good, remove the links to it. For a 5xx, look \
                at the server logs. If the page opens normally in a browser, the server may be \
                refusing crawlers or limiting how fast they go: crawl again more slowly.",
        },
    ),
    (
        "fetch-error",
        Explanation {
            meaning: "The crawler asked for this URL and got no valid answer. The request timed \
                out, the connection failed, the domain name did not resolve or the security \
                certificate was not accepted. The detail of each URL says which.",
            why: "There is not even an error page to show. Visitors wait and get nothing, and \
                search engines cannot read the page.",
            fix: "Open the URL in a browser to see whether it always fails. If it does, check the \
                host name in the link, the certificate and the server. If it only fails for the \
                crawler, look for a firewall that blocks it or a server that cannot keep up, and \
                crawl again more slowly.",
        },
    ),
    (
        "redirect-loop",
        Explanation {
            meaning: "This URL redirects to itself, or to others that lead back to an address \
                already visited. No page is ever reached. Each loop is reported on the \
                first URL that leads into it or, when none does, on one of its own.",
            why: "Browsers give up and show an error, and search engines have nothing to index.",
            fix: "Follow the chain shown for the URL and correct the redirect that sends it back, \
                so that it ends in a page that answers 200. The usual cause is two rules that \
                contradict each other, such as one that adds the final slash and another that \
                removes it. A URL that redirects to itself may be waiting for a cookie, which \
                crawlers normally do not keep: let it answer without one.",
        },
    ),
    (
        "missing-title",
        Explanation {
            meaning: "The page has no `<title>` in its `<head>`, or the title is empty.",
            why: "The title is normally the headline of the page in search results, and the text \
                of its browser tab. Without it, search engines have to make one up from the rest \
                of the page.",
            fix: "Add a `<title>` that says what this page is about, different from the title of \
                every other page. Between 20 and 60 characters is a good length.",
        },
    ),
    (
        "canonical-broken",
        Explanation {
            meaning: "The page names another URL as its main version (its canonical), but that \
                URL redirects, answers with an error, could not be fetched or is blocked by \
                robots.txt. Only canonicals that point to a URL seen in this crawl are checked.",
            why: "A canonical asks search engines to show the other URL instead of this one. If \
                they cannot use that URL, they may ignore the request and choose for themselves, \
                or show neither.",
            fix: "Point the canonical to the final address of a page that answers 200 and can be \
                indexed. If this page is the main version, its canonical should be its own URL.",
        },
    ),
    (
        "noindex-in-sitemap",
        Explanation {
            meaning: "The sitemap lists this page, which asks search engines not to index it \
                (noindex).",
            why: "The two messages contradict each other: the sitemap offers the page for \
                search results and the page itself declines. Search engines obey the noindex, so \
                the page will not appear.",
            fix: "Decide which one is right. If the page should appear in search results, remove \
                the noindex. If not, take it out of the sitemap.",
        },
    ),
    (
        "sitemap-non-200",
        Explanation {
            meaning: "The sitemap lists a URL that is not a working page: it redirects, answers \
                with an error or could not be fetched.",
            why: "A sitemap is the list of pages you want search engines to visit. Each entry \
                that does not work costs them a visit and makes the list less reliable.",
            fix: "Replace redirected URLs with their final address and remove the ones that no \
                longer exist. If the sitemap is generated automatically, correct the tool that \
                writes it so that they do not come back. If the page should be working, repair \
                the page instead.",
        },
    ),
    (
        "mixed-content",
        Explanation {
            meaning: "This page is served over HTTPS, but its HTML loads images, scripts, \
                styles, frames, audio or video from `http://` addresses.",
            why: "Browsers block insecure scripts, styles and frames, so parts of the page may \
                not work. Insecure images, audio and video may not load, or the browser may stop \
                showing the page as secure.",
            fix: "Change those addresses to `https://`. If the other server does not support \
                HTTPS, host the file on your own site or remove it.",
        },
    ),
    (
        "redirect-chain",
        Explanation {
            meaning: "This URL redirects to another one that also redirects: it takes two or \
                more redirects to get to the end. Each chain is reported once, on its first URL.",
            why: "Every redirect adds a wait before the page appears, and search engines may \
                give up on very long chains.",
            fix: "Redirect the first URL straight to the final one, and do the same with the \
                ones in between. Then update the links that still use the old addresses.",
        },
    ),
    (
        "internal-redirect-link",
        Explanation {
            meaning: "Pages of this site link to this URL, which redirects to a different \
                address.",
            why: "The links work, but each click and each visit from a search engine takes an \
                extra step. It usually means that a page moved and the links to it were not \
                updated.",
            fix: "Change the links so that they point to the final address. When the link is in \
                a menu or a footer, one change in the template corrects every page. If the \
                redirect is there on purpose, for example to choose a language, the links can \
                stay as they are.",
        },
    ),
    (
        "broken-external-link",
        Explanation {
            meaning: "This site links to an address on another site that answers with an error \
                or does not answer at all. External links are only checked with \
                `--check-external`.",
            why: "Visitors who follow the link find nothing, and whatever the link was meant to \
                support is left without its source.",
            fix: "Open the address in a browser first, because some sites refuse crawlers and \
                work for people. If it really is broken, link to the new address or to another \
                source, or remove the link.",
        },
    ),
    (
        "duplicate-title",
        Explanation {
            meaning: "Two or more pages that can appear in search results have the same title. \
                Capital letters are ignored in the comparison.",
            why: "Neither people nor search engines can tell the pages apart by their title, so \
                the result that appears may not be the page you would choose.",
            fix: "Give each page a title that names what is different about it. If the pages are \
                really the same, keep one and redirect the others to it, or make it their \
                canonical.",
        },
    ),
    (
        "duplicate-description",
        Explanation {
            meaning: "Two or more pages that can appear in search results have the same meta \
                description. Capital letters are ignored in the comparison.",
            why: "The description can appear under the title in search results. One that is \
                repeated does not say what each page offers, and search engines often replace it \
                with text from the page.",
            fix: "Write a description for each page, starting with the most important ones. For \
                the rest, no description is better than a repeated one: search engines will pick \
                a passage from the page.",
        },
    ),
    (
        "duplicate-content",
        Explanation {
            meaning: "Two or more pages that can appear in search results have exactly the same \
                text, menus and footers included.",
            why: "Search engines usually show only one of the copies, and it may not be the one \
                you want. Links to the page are also spread over several addresses.",
            fix: "Choose the version you want to keep. Redirect the others to it or, if they \
                have to stay online, make it their canonical. If the pages look different in a \
                browser, their content is probably added with JavaScript, which this crawler \
                does not run: check that the server sends the text of each page.",
        },
    ),
    (
        "multiple-titles",
        Explanation {
            meaning: "The page has more than one `<title>` in its `<head>`.",
            why: "Only one can be used. Browsers show the first, and search engines may not \
                choose the one you meant.",
            fix: "Keep one `<title>` and remove the rest. The usual cause is that two parts of \
                the site write it, such as the theme and an SEO plugin: switch it off in one of \
                them.",
        },
    ),
    (
        "multiple-descriptions",
        Explanation {
            meaning: "The page has more than one meta description.",
            why: "You cannot know which one search engines will use, and they may use neither.",
            fix: "Keep one and remove the rest. The usual cause is that two parts of the site \
                write it, such as the theme and an SEO plugin: switch it off in one of them.",
        },
    ),
    (
        "multiple-canonicals",
        Explanation {
            meaning: "The page has more than one canonical link, the tag that names its main \
                version. It is reported even when they all give the same URL.",
            why: "If the canonicals name different URLs, search engines are likely to ignore them \
                all and choose the main version themselves. If they agree nothing is wrong yet, \
                but a change in only one of them would create the conflict.",
            fix: "Keep one `<link rel=\"canonical\">` in the `<head>`, with the right URL. The \
                usual cause is that two parts of the site write it, such as the theme and an SEO \
                plugin: switch it off in one of them.",
        },
    ),
    (
        "missing-description",
        Explanation {
            meaning: "The page has no meta description, or it is empty.",
            why: "Search engines will take a passage from the page to show under its title. That \
                often works well, but you lose the chance to say in your own words why the page \
                is worth a visit.",
            fix: "Write one for the pages that matter most in search, between 70 and 160 \
                characters long. For large groups of similar pages, build it from a template \
                with the details of each one.",
        },
    ),
    (
        "missing-h1",
        Explanation {
            meaning: "The page has no main heading (`<h1>`) with text in it. A heading that \
                contains only an image, such as a logo, is reported too.",
            why: "The main heading tells visitors and search engines what the page is about. \
                People who use a screen reader often move through a page by its headings.",
            fix: "Add an `<h1>` with the subject of the page at the start of its content. If the \
                page already shows a large heading, it may only need the right tag.",
        },
    ),
    (
        "orphan-page",
        Explanation {
            meaning: "The sitemap lists this page, but the crawler found no way to reach it by \
                following links from the start page.",
            why: "Visitors who browse the site will not find it, and search engines take the \
                lack of links as a sign that it matters little. Sometimes it is an old page that \
                nobody remembered to remove.",
            fix: "If the page is useful, link to it from the section where it belongs. If not, \
                delete it and take it out of the sitemap. If you can see a link to it in the \
                browser, that link is probably added with JavaScript, which this crawler does \
                not run.",
        },
    ),
    (
        "http-page",
        Explanation {
            meaning: "The page is served over `http://`, without encryption. Pages on your own \
                computer (`localhost`, `127.0.0.1`) are not reported: going without HTTPS is \
                normal there.",
            why: "Browsers mark the page as not secure, what visitors type can be read on the \
                way, and search engines prefer the HTTPS version of a page when there is one.",
            fix: "Install a certificate, which many hosting companies include for free. Then \
                redirect every `http://` URL to its `https://` version with a 301, and update \
                the links and the sitemap.",
        },
    ),
    (
        "image-missing-alt",
        Explanation {
            meaning: "Some images on the page have no `alt` attribute, the text that describes \
                an image to those who cannot see it. An empty one (`alt=\"\"`) is correct for \
                decoration and is not reported.",
            why: "People who use a screen reader do not know what the image shows, or hear its \
                file name instead. Search engines also use this text to understand the image.",
            fix: "Describe in a few words what each image shows. If it is only decoration, add \
                an empty `alt=\"\"` so that screen readers skip it.",
        },
    ),
    (
        "missing-lang",
        Explanation {
            meaning: "The page does not say what language it is in: its `<html>` tag has no \
                `lang` attribute, or it is empty.",
            why: "Screen readers use it to choose the right pronunciation, and browsers to offer \
                a translation. It matters more for accessibility than for search, because search \
                engines mostly work out the language from the text.",
            fix: "Add the language of the page to the tag, for example `<html lang=\"en\">` for \
                English. In most sites it is a single change in the template.",
        },
    ),
    (
        "missing-viewport",
        Explanation {
            meaning: "The page has no viewport tag, the one that tells phones to fit the page to \
                their screen.",
            why: "Without it, phones draw the page as if for a computer screen and shrink it, so \
                the text is too small to read. Google uses the mobile version of a site for its \
                results.",
            fix: "Add `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">` \
                to the `<head>`, usually in the template. Then check the page on a phone, because \
                the design may need changes too.",
        },
    ),
    (
        "title-too-long",
        Explanation {
            meaning: "The title of the page has more than 60 characters.",
            why: "Search results have limited room and usually cut long titles, so people may \
                not see the end. The exact point depends on the width of the letters and on the \
                screen.",
            fix: "Put the important words first. If what gets cut is needed to understand the \
                title, shorten it. If it is only the name of the site, it can stay.",
        },
    ),
    (
        "title-too-short",
        Explanation {
            meaning: "The title of the page has fewer than 20 characters.",
            why: "A title such as \"Home\" or \"Services\" does not tell people who see it in \
                search results what they will find, or whose page it is.",
            fix: "Add what makes the page specific: the product, the subject, the place or the \
                name of the business. If the title is already clear, it can stay.",
        },
    ),
    (
        "description-too-long",
        Explanation {
            meaning: "The meta description of the page has more than 160 characters.",
            why: "Search results usually cut long descriptions, often in the middle of a \
                sentence.",
            fix: "Say the most important thing within the first 160 characters. What comes after \
                does no harm, but people may not see it.",
        },
    ),
    (
        "description-too-short",
        Explanation {
            meaning: "The meta description of the page has fewer than 70 characters.",
            why: "There is room to say more, and search engines may replace a very short \
                description with text from the page.",
            fix: "Use the space to say what visitors will find on the page and why it is useful \
                to them.",
        },
    ),
    (
        "multiple-h1",
        Explanation {
            meaning: "The page has more than one main heading (`<h1>`) with text in it.",
            why: "It is allowed, and search engines can handle it. But when several headings \
                claim to be the main one, the subject of the page is less clear, above all to \
                people who use a screen reader.",
            fix: "Keep one `<h1>` for the subject of the page and turn the others into `<h2>`. \
                If the page is organised that way on purpose, it can stay.",
        },
    ),
    (
        "missing-canonical",
        Explanation {
            meaning: "The HTML of the page has no canonical link, the tag that names the main \
                version of a page. A canonical sent as an HTTP header is not detected.",
            why: "The same page can often be opened at several addresses, for example with \
                tracking parameters at the end. Without a canonical, search engines decide which \
                one is the main one.",
            fix: "Add a `<link rel=\"canonical\">` to the `<head>` with the full, clean URL of \
                the page itself. Most content management systems and SEO plugins can do it for \
                every page.",
        },
    ),
    (
        "canonicalised",
        Explanation {
            meaning: "The page names a different URL as its main version (its canonical). Any \
                difference counts, such as a final slash, `www` or `http://` instead of \
                `https://`.",
            why: "The page is asking search engines to show the other URL in its place. That is \
                right for filtered, sorted or tracking versions of a page, and a problem if this \
                page should appear in search results itself.",
            fix: "Check that each of these pages is meant to give way to the other one. If this \
                page is the main version, change its canonical to its own URL, exactly as it is \
                written here.",
        },
    ),
    (
        "noindex",
        Explanation {
            meaning: "The page asks search engines not to show it in their results, with a \
                robots meta tag or an `X-Robots-Tag` header.",
            why: "That is right for a shopping basket, an internal search or a thank-you page. \
                On a page that people should be able to find, it is a mistake that keeps it out \
                of search results.",
            fix: "Look through the list. Where a page should appear in search results, remove the \
                noindex. The rest can stay as they are.",
        },
    ),
    (
        "blocked-by-robots",
        Explanation {
            meaning: "This site links to this URL, but its robots.txt does not let the crawler \
                visit it, so it was not requested. If robots.txt itself answers with a 5xx error, \
                every URL counts as blocked.",
            why: "Blocking is useful for areas with nothing to offer in search, such as a \
                shopping basket. But it does not guarantee that a URL stays out of search \
                results: it can still appear, without a description, if other pages link to it.",
            fix: "Check that each block is intended, and remove the rule from robots.txt where it \
                is not. To keep a page out of search results, let search engines visit it and add \
                a noindex, because they cannot see a noindex on a page they may not open.",
        },
    ),
    (
        "not-in-sitemap",
        Explanation {
            meaning: "The page can appear in search results, but the sitemap does not list it.",
            why: "Search engines can still find it through links. The sitemap helps them to \
                discover it sooner and to notice when it changes.",
            fix: "Add the page to the sitemap, or have the sitemap generated automatically so \
                that it is always complete. If the page should not appear in search results, \
                give it a noindex instead.",
        },
    ),
    (
        "slow-response",
        Explanation {
            meaning: "The server took more than 2 seconds to start answering when the crawler \
                asked for this page.",
            why: "Visitors wait all that time before anything appears. When a server is slow, \
                search engines also visit fewer pages.",
            fix: "This is a single measurement, and the crawl itself puts some load on the \
                server, so first crawl again with a lower `--concurrency`. If the page is still \
                slow, whoever runs the server should look at its cache, its database queries and \
                its load.",
        },
    ),
    (
        "deep-page",
        Explanation {
            meaning: "The shortest way from the start page to this one takes more than 4 clicks.",
            why: "Few visitors go that far, and search engines tend to visit distant pages less \
                often and to consider them less important.",
            fix: "If the page matters, link to it from a page closer to the start: a category, a \
                guide or a list of related pages. The usual cause is a long list split into many \
                pages.",
        },
    ),
    (
        "no-sitemap",
        Explanation {
            meaning: "No XML sitemap could be read. The crawler tries the addresses given in \
                robots.txt or, if there are none, `/sitemap.xml`.",
            why: "Search engines can find pages by following links, but a sitemap helps them to \
                discover new pages and the ones with few links.",
            fix: "Generate a sitemap with the pages that should appear in search results, and \
                add a `Sitemap:` line with its full address to robots.txt. If there is one \
                already, check that the address in robots.txt is right and that it answers 200.",
        },
    ),
    (
        "no-robots-txt",
        Explanation {
            meaning: "The site has no robots.txt: asking for `/robots.txt` gives a 4xx error, \
                such as a 404.",
            why: "It is not a problem in itself, because it means that crawlers may visit \
                everything. But it is the usual place to say where the sitemap is, and to keep \
                crawlers away from areas with nothing to offer in search.",
            fix: "Publish a text file at `/robots.txt` with a `Sitemap:` line and only the blocks \
                you need. Without any `Disallow:` rule, everything stays open.",
        },
    ),
];
