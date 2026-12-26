// Every word of the report in English, except the explanations of the rules
// (src/explanations/) and the details of the findings (src/detail.rs), which
// come with the data.
//
// Another language is another file like this one, with the same keys (a test
// in ../html.rs checks it). Values are plain text unless the key ends in
// "Html"; in those, whatever comes in as an argument has already been escaped.
const TEXT = (() => {
  'use strict';
  const whole = new Intl.NumberFormat('en-GB');
  const oneDecimal = new Intl.NumberFormat('en-GB', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const num = (x) => whole.format(x);
  const count = (x, one, many) => `${num(x)} ${x === 1 ? one : many ?? one + 's'}`;
  const urls = (n) => count(n, 'URL');
  const list = (parts) => (parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')} and ${parts.at(-1)}`);
  const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

  // A number and its unit stay on one line: the space between them does not break.
  const ms = (v) => (v >= 1000 ? `${oneDecimal.format(v / 1000)}\u00a0s` : `${v}\u00a0ms`);

  return {
    lang: 'en',
    num,
    ms,
    bytes: (v) => (v >= 1048576 ? `${oneDecimal.format(v / 1048576)}\u00a0MB` : v >= 1024 ? `${oneDecimal.format(v / 1024)}\u00a0KB` : `${v}\u00a0B`),
    duration: (s) =>
      s < 60 ? `${s < 10 ? oneDecimal.format(s) : Math.round(s)}\u00a0s`
      : s < 3600 ? `${Math.floor(s / 60)}\u00a0min ${Math.floor(s % 60)}\u00a0s`
      : `${Math.floor(s / 3600)}\u00a0h ${Math.floor((s % 3600) / 60)}\u00a0min`,
    /** "23 December 2026, 12:10 (UTC+1)" */
    date: (d) => `${d.day} ${MONTHS[d.month - 1]} ${d.year}, ${d.time}${d.zone ? ` (${d.zone})` : ''}`,

    // What the page says before any data: the elements with data-t (their
    // content), data-t-label (aria-label) and data-t-hint (placeholder).
    // {tool} is the name of the program.
    pageHtml: {
      skip: 'Skip to the report',
      brand: '<b>{tool}</b> report',
      titlePrefix: 'Crawl report for ',
      navMap: 'Depth map',
      navFix: 'What to fix',
      navUrls: 'All URLs',
      navAbout: 'About<span class="wide"> this crawl</span>',
      mapTitle: 'Depth map',
      mapLede: 'Every URL the crawler found, in rows by how many clicks it takes to reach it from the start page. One mark is one URL<span class="no-print">: point at it to see which, press it to open everything known about it</span>.',
      lens: 'Mark each URL by',
      lensResponse: 'what the server answered',
      lensIssues: 'what needs fixing',
      mapHelp: 'Arrow keys move between URLs, Page Up and Page Down between rows. Enter opens the details of the URL.',
      fixTitle: 'What to fix',
      urlsTitle: 'All URLs',
      urlsLede: 'Every URL in the crawl<span class="no-print">. Open one to see what the crawler recorded about it and which pages link to it</span>.<span class="print-only"> Paper shows only the rows that were on screen: <code>pages.csv</code> has them all.</span>',
      search: 'Search',
      answers: 'Server answer',
      issues: 'Issues',
      kinds: 'Kind of URL',
      empty: 'No URL matches these filters.',
      clear: 'Clear the filters',
      previous: 'Previous',
      next: 'Next',
      aboutTitle: 'About this crawl',
      aboutLede: 'How the numbers above were obtained, so the crawl can be repeated and compared.',
      footTool: 'is an open-source SEO crawler for the command line:',
      footOffline: 'This report is a single file. It works offline and loads nothing from the network.',
      close: 'Close',
      openUrl: 'Open this URL in a new tab',
      copyUrl: 'Copy the URL',
    },
    pageLabels: {
      tally: 'What the checks found',
      sections: 'Sections of this report',
      legend: 'Legend. Press a mark to show only those URLs on the map',
      searchHint: 'Part of a URL or of a title',
      tablePages: 'Pages of the URL table',
    },
    documentTitle: (host, tool) => `${host}: ${tool} report`,

    // ---------------------------------------------------------- vocabulary
    severity: {
      error: { title: 'Errors', about: 'Broken for visitors or for search engines. Fix these first.', count: (n) => count(n, 'error'), noun: (n) => (n === 1 ? 'error' : 'errors') },
      warning: { title: 'Warnings', about: 'Probably hurting. Worth a look.', count: (n) => count(n, 'warning'), noun: (n) => (n === 1 ? 'warning' : 'warnings') },
      notice: { title: 'Notices', about: 'Good to know. Often intentional.', count: (n) => count(n, 'notice'), noun: (n) => (n === 1 ? 'notice' : 'notices') },
    },
    reasons: {
      200: 'OK', 201: 'Created', 204: 'No Content', 301: 'Moved Permanently', 302: 'Found', 303: 'See Other',
      307: 'Temporary Redirect', 308: 'Permanent Redirect', 400: 'Bad Request', 401: 'Unauthorized', 403: 'Forbidden',
      404: 'Not Found', 410: 'Gone', 429: 'Too Many Requests', 500: 'Internal Server Error', 502: 'Bad Gateway',
      503: 'Service Unavailable', 504: 'Gateway Timeout',
    },
    blocked: 'Blocked by robots.txt',
    blockedShort: 'blocked',
    noAnswer: 'No answer',
    noAnswerShort: 'no answer',
    notRequested: 'Not requested',
    notRequestedShort: 'not fetched',
    errorAnswer: 'Error',
    kinds: { external: 'Link to another site', page: 'Page', redirect: 'Redirect', url: 'URL', image: 'Image', pdf: 'PDF', file: 'File' },
    kindAndType: (kind, type) => `${kind} (${type})`,
    redirectsTo: (target) => `Redirects to ${target}`,
    /** Why a URL cannot be indexed, by the value in the data. */
    why: {
      'blocked by robots.txt': 'blocked by robots.txt',
      redirect: 'redirect',
      'request failed': 'request failed',
      'non-200 status': 'non-200 status',
      noindex: 'noindex',
      canonicalised: 'canonicalised',
    },
    yes: 'Yes',
    no: 'No',
    none: 'None',
    noTitle: 'No title',

    // ---------------------------------------------------------- masthead
    verdictErrors: (n, total) => (n === 1 ? `1 of ${num(total)} URLs has an error to fix first.` : `${num(n)} of ${num(total)} URLs have errors to fix first.`),
    verdictWarnings: (n, total) => `No errors. ${n === 1 ? `1 of ${num(total)} URLs has a warning` : `${num(n)} of ${num(total)} URLs have warnings`} worth a look.`,
    verdictClean: (total) => `No errors and no warnings on ${urls(total)}.`,
    verdictEmpty: 'No URL was crawled.',
    lede: (tool, seed, s, broken, files, duration) => {
      const parts = [`${count(s.html_pages, 'page')} (${num(s.indexable_pages)} of them indexable)`];
      if (files > 0) parts.push(count(files, 'image or other file', 'images and other files'));
      if (s.redirects) parts.push(count(s.redirects, 'redirect'));
      if (broken) parts.push(count(broken, 'broken URL'));
      if (s.blocked_by_robots) parts.push(`${num(s.blocked_by_robots)} blocked by robots.txt`);
      return `Starting at ${seed}, ${tool} followed every link and found ${urls(s.internal_urls)}: ${list(parts)}.`
        + (s.external_urls_checked ? ` It also checked ${count(s.external_urls_checked, 'link')} to other sites.` : '')
        + ` The crawl took ${duration}.`;
    },
    truncated: (limit) => `The crawl stopped at its limit of ${num(limit)} URLs. The site has more URLs than this report covers.`,
    interrupted: 'The crawl was interrupted before it finished. This report covers only the URLs reached until then.',
    onUrls: (n) => `on ${urls(n)}`,
    ofChecks: (n) => `of ${num(n)} checks`,
    foundNothing: 'found nothing',

    // ---------------------------------------------------------- depth map
    lenses: {
      response: {
        note: 'OK is a 200 answer. Broken is a 4xx or 5xx error, or no answer at all. Small squares are images and other files.',
        quiet: 'all OK',
        groups: {
          ok: { label: 'OK' },
          redirect: { label: 'Redirect', say: (n) => count(n, 'redirect') },
          broken: { label: 'Broken', say: (n) => `${num(n)} broken` },
          blocked: { label: 'Not fetched', say: (n) => `${num(n)} not fetched` },
        },
      },
      issues: {
        note: 'Each URL shows the most serious thing found on it. Small squares are images and other files.',
        quiet: 'nothing to fix',
        groups: {
          err: { label: 'Errors', say: (n) => `${num(n)} with errors` },
          warn: { label: 'Warnings', say: (n) => `${num(n)} with warnings` },
          note: { label: 'Notices only', say: (n) => `${num(n)} with notices only` },
          none: { label: 'Nothing found' },
        },
      },
    },
    startPage: 'The start page',
    startPageShort: 'Start page',
    clicksFromStart: (n) => `${count(n, 'click')} from the start page`,
    clicksUnit: (n) => (n === 1 ? 'click' : 'clicks'),
    unlinked: { name: 'In the sitemap, but no page links to them', short: 'No link', unit: 'sitemap only' },
    external: { name: 'Links to other sites', short: 'Off site', unit: 'other hosts' },
    rowLabel: (name, n) => `${name}: ${urls(n)}`,
    deeper: (clicks) => `Deeper than ${count(clicks, 'click')}. Search engines visit pages this far down less often.`,
    urls,
    shown: (n) => `${num(n)} shown`,
    onlyGroup: (label, n) => `Showing only ${label.toLowerCase()}: ${urls(n)}.`,
    onlyRule: (n, title) => `Showing only the ${urls(n)} with this finding: ${title}.`,
    showAll: 'Show every URL again',
    showingAll: 'Showing every URL again.',

    // ---------------------------------------------------------- what to fix
    fixLede: (checks, found) => (found
      ? `${num(checks)} checks ran on every URL and ${num(found)} of them found something. Each one says what it means, why it matters, how to fix it and where it is.`
      : `${num(checks)} checks ran on every URL and none of them found anything.`),
    findingsOn: (finds, n) => `${count(finds, 'finding')}${n ? ` on ${urls(n)}` : ''}.`,
    allClean: { error: (n) => `None. All ${num(n)} error checks came back clean.`, warning: (n) => `None. All ${num(n)} warning checks came back clean.`, notice: (n) => `None. All ${num(n)} notice checks came back clean.` },
    quietChecks: (n) => `${count(n, 'check')} found nothing`,
    meaning: 'What it means',
    whyItMatters: 'Why it matters',
    howToFix: 'How to fix it',
    widespread: (n, pages) => `This is on ${n >= pages ? 'every page' : `${num(n)} of the ${num(pages)} pages`}. Something this widespread usually has one cause, in a template or in the server settings: fix it there once.`,
    showOnMap: 'Show on the map',
    listInTable: 'List in the URL table',
    copyUrls: (n) => `Copy ${n === 1 ? 'the URL' : `the ${num(n)} URLs`}`,
    showMore: (n) => `Show ${num(n)} more`,
    shownOf: (n, total) => `${num(n)} of ${num(total)} shown.`,
    allInCsvHtml: 'All of them are in <code>issues.csv</code>.',

    // ---------------------------------------------------------- all URLs
    columns: {
      url: { label: 'URL', asc: 'A to Z', desc: 'Z to A' },
      status: { label: 'Answer', asc: 'lowest code first', desc: 'highest code first' },
      depth: { label: 'Clicks', asc: 'closest to the start first', desc: 'deepest first' },
      index: { label: 'Indexable', asc: 'indexable first', desc: 'not indexable first' },
      title: { label: 'Title', asc: 'A to Z', desc: 'Z to A' },
      issues: { label: 'Issues', asc: 'fewest first', desc: 'most serious first' },
      ms: { label: 'Time', asc: 'fastest first', desc: 'slowest first' },
      inl: { label: 'Links in', asc: 'fewest first', desc: 'most first' },
    },
    sortable: 'Sortable',
    all: 'All',
    issueFilter: { any: 'Any', err: 'With errors', warn: 'With warnings', note: 'With notices', none: 'Nothing found', oneCheck: 'One check' },
    kindFilter: { all: 'All', page: 'Pages', file: 'Images and other files', ext: 'Links to other sites' },
    tableStatus: (n, total, from, to, column, order) =>
      `${n === total ? urls(n) : `${num(n)} of ${urls(total)} match`}.`
      + (from ? ` Showing ${num(from)} to ${num(to)}.` : '')
      + ` Sorted by ${column === 'URL' ? column : column.toLowerCase()}, ${order}.`,
    pageOf: (n, total) => `Page ${num(n)} of ${num(total)}`,

    // ---------------------------------------------------------- about this crawl
    about: {
      crawl: 'The crawl',
      startUrl: 'Start URL',
      started: 'Started',
      took: 'Took',
      urlsFound: 'URLs found',
      urlsFoundValue: (inside, outside) => `${num(inside)} on this site${outside ? `, and ${count(outside, 'link')} to other sites checked` : ''}`,
      ranToTheEnd: 'Ran to the end',
      stoppedAtLimit: (limit) => `No: it stopped at the limit of ${num(limit)} URLs`,
      wasInterrupted: 'No: it was interrupted',
      settings: 'Settings',
      concurrency: 'Requests at once',
      delay: 'Pause between requests',
      maxPages: 'URL limit',
      maxDepth: 'Depth limit',
      maxDepthValue: (n) => count(n, 'click'),
      timeout: 'Timeout',
      timeoutValue: (s) => `${num(s)}\u00a0s for each request`,
      robots: 'robots.txt',
      obeyed: 'Obeyed',
      ignored: 'Ignored',
      sitemaps: 'Sitemaps',
      read: 'Read',
      notRead: 'Not read',
      external: 'Links to other sites',
      checked: 'Checked',
      notChecked: 'Not checked',
      subdomains: 'Subdomains',
      crawled: 'Crawled',
      notCrawled: 'Not crawled',
      include: 'Only URLs matching',
      exclude: 'Skipping URLs matching',
      noFilter: 'No filter',
      userAgent: 'Identified as',
      access: 'Access',
      credentials: 'With a user name and a password, which are not saved here',
      files: 'robots.txt and sitemaps',
      noAnswer: 'no answer',
      crawlDelay: (s) => `asks for ${s} s between requests`,
      sitemapIndex: (n) => `index of ${count(n, 'sitemap')}`,
      urlsInSitemaps: 'URLs in sitemaps',
      howToRead: 'How to read this report',
      notes: (limits) => [
        'Pages are read as the server sends them. Scripts are not run, so links and text that only appear after JavaScript runs are not seen.',
        'The depth of a URL is the smallest number of clicks from the start URL. Following a redirect does not count as a click.',
        'Images and other files are requested to see that they answer. Only HTML pages are read for content.',
        `Thresholds: a title should have ${limits.title[0]} to ${limits.title[1]} characters and a description ${limits.description[0]} to ${limits.description[1]}. An answer is slow above ${count(limits.slow_ms / 1000, 'second')}, and a page is deep beyond ${count(limits.deep_clicks, 'click')}.`,
        'There is no overall score. Errors are broken, warnings probably hurt, notices are often intentional: what counts is which ones matter for this site.',
      ],
      again: 'Run it again',
      command: 'The command that repeats this crawl:',
      madeWithHtml: (tool, version) => `Made with ${tool} ${version}. Next to this file, <code>pages.csv</code>, <code>links.csv</code>, <code>issues.csv</code> and <code>crawl.json</code> hold the same data in full.`,
    },

    // ---------------------------------------------------------- the sheet of one URL
    sheet: {
      inTable: 'in the table',
      withFinding: 'with this finding',
      inRow: 'in this row of the map',
      position: (n, total, where) => `${num(n)} of ${num(total)} ${where}`,
      backTo: (path) => `Back to ${path}`,
      findings: (n) => `${count(n, 'finding')} on this URL`,
      nothing: 'Nothing to fix on this URL',
      seeAll: (n) => `See all ${num(n)} URLs with this finding`,
      answer: 'Answer',
      status: 'Status',
      error: 'Error',
      contentType: 'Content type',
      responseTime: 'Response time',
      size: 'Size',
      redirectsTo: 'It redirects to:',
      loop: 'It comes back to a URL already visited: a redirect loop.',
      indexing: 'Indexing',
      indexable: 'Can be indexed',
      notBecause: (why) => `No: ${why}`,
      notAPage: 'Not a page',
      robots: 'robots.txt',
      robotsForbids: 'Forbids crawling this URL',
      robotsAllows: 'Allows this URL',
      inSitemap: 'In the sitemap',
      canonical: 'Canonical',
      thisUrl: 'This URL',
      canonicalTags: (n) => `(${num(n)} canonical tags)`,
      metaRobots: 'Meta robots',
      robotsHeader: 'X-Robots-Tag',
      content: 'Content',
      title: 'Title',
      titleTags: (n) => `(${num(n)} title tags)`,
      description: 'Description',
      descriptionTags: (n) => `(${num(n)} description tags)`,
      characters: (n) => `(${count(n, 'character')})`,
      heading: 'Main heading',
      headings: (n) => `(${num(n)} main headings)`,
      subheadings: 'Subheadings',
      subheadingsValue: (n) => count(n, 'second-level heading'),
      language: 'Language',
      notDeclared: 'Not declared',
      viewport: 'Viewport',
      set: 'Set',
      notSet: 'Not set',
      words: 'Words',
      images: 'Images',
      imagesValue: (n, missing) => `${num(n)}, ${missing ? `${num(missing)} without alt text` : 'all with alt text'}`,
      structuredData: 'Structured data',
      jsonLd: (n) => count(n, 'JSON-LD block'),
      openGraph: 'Open Graph',
      present: 'Present',
      missing: 'Missing',
      hreflang: 'Hreflang',
      alternates: (n) => count(n, 'alternate'),
      insecure: 'Insecure resources',
      links: 'Links',
      clicks: 'Clicks from the start',
      notLinked: 'No page links to it',
      linkedFrom: 'Linked from',
      pages: (n) => count(n, 'page'),
      onlyRedirected: 'No page: it is reached through a redirect',
      linksOut: 'Links out',
      linksOutValue: (inside, outside) => `${num(inside)} to this site, ${num(outside)} to other sites`,
      way: 'A shortest way here from the start page:',
      linking: (shown, total) => (total > shown
        ? `${shown === 1 ? 'One' : `The first ${num(shown)}`} of the ${num(total)} pages that link here (all of them are in links.csv):`
        : shown === 1 ? 'The page that links here:' : 'Pages that link here:'),
      redirecting: (shown, total) => (total > shown
        ? `The first ${num(shown)} of the ${urls(total)} that redirect here (all of them are in pages.csv):`
        : shown === 1 ? 'The URL that redirects here:' : 'URLs that redirect here:'),
      asImage: 'As an image',
      withTextHtml: (text) => `With the text “${text}”`,
      withNoText: 'With no text',
      nofollow: 'nofollow',
    },
    copied: (n) => (n === 1 ? 'Copied' : `Copied ${num(n)} URLs`),
    cannotCopy: 'Copying is not available here',
  };
})();
