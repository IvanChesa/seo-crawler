// Turns the crawl.json files in ../data into the compact data the report
// embeds, and writes them into ../mockup.html between its data markers.
//
//   node design/report/tools/build-data.mjs            # rewrite the data in mockup.html
//   node design/report/tools/build-data.mjs --print    # print each dataset's size, change nothing
//
// The compact shape is a proposal for block 1.3: it is what the Rust program
// would embed in report.html. It is described in ../README.md.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');

/** Datasets embedded in the mockup: [key, folder under data/]. */
const DATASETS = [
  ['ivanchesa', 'ivanchesa.com'],
  ['test-site', 'test-site'],
];

/** How many linking pages are kept per URL (the count is always exact). */
const INLINK_SAMPLE = 12;

/** Same order and wording as `RULES` in src/checks.rs. */
const RULES = [
  ['broken-page', 'error', 'Internal URL answers with a 4xx or 5xx error'],
  ['fetch-error', 'error', 'Internal URL could not be fetched'],
  ['redirect-loop', 'error', 'Redirect that never ends'],
  ['missing-title', 'error', 'Page without a <title>'],
  ['canonical-broken', 'error', 'Canonical points to a URL that is not a 200 page'],
  ['noindex-in-sitemap', 'error', 'Sitemap lists a noindex page'],
  ['sitemap-non-200', 'error', 'Sitemap lists a URL that does not answer 200'],
  ['mixed-content', 'error', 'HTTPS page loads resources over HTTP'],
  ['redirect-chain', 'warning', 'Redirect chain (two or more hops)'],
  ['internal-redirect-link', 'warning', 'Internal links point to a URL that redirects'],
  ['broken-external-link', 'warning', 'External link target answers with an error'],
  ['duplicate-title', 'warning', 'Same <title> on several indexable pages'],
  ['duplicate-description', 'warning', 'Same meta description on several indexable pages'],
  ['duplicate-content', 'warning', 'Identical text on several indexable pages'],
  ['multiple-titles', 'warning', 'More than one <title>'],
  ['multiple-descriptions', 'warning', 'More than one meta description'],
  ['multiple-canonicals', 'warning', 'More than one canonical'],
  ['missing-description', 'warning', 'Page without a meta description'],
  ['missing-h1', 'warning', 'Page without an <h1>'],
  ['orphan-page', 'warning', 'In the sitemap, but no page links to it'],
  ['http-page', 'warning', 'Page served over plain HTTP'],
  ['image-missing-alt', 'warning', 'Images without an alt attribute'],
  ['missing-lang', 'warning', 'No lang attribute on <html>'],
  ['missing-viewport', 'warning', 'No viewport meta tag (not mobile-friendly)'],
  ['title-too-long', 'notice', 'Title longer than 60 characters'],
  ['title-too-short', 'notice', 'Title shorter than 20 characters'],
  ['description-too-long', 'notice', 'Meta description longer than 160 characters'],
  ['description-too-short', 'notice', 'Meta description shorter than 70 characters'],
  ['multiple-h1', 'notice', 'More than one <h1>'],
  ['missing-canonical', 'notice', 'Page without a canonical'],
  ['canonicalised', 'notice', 'Canonical points to a different URL'],
  ['noindex', 'notice', 'Page is noindex'],
  ['blocked-by-robots', 'notice', 'Linked internally but blocked by robots.txt'],
  ['not-in-sitemap', 'notice', 'Indexable page missing from the sitemap'],
  ['slow-response', 'notice', 'Server took more than 2 seconds to answer'],
  ['deep-page', 'notice', 'More than 4 clicks away from the start page'],
  ['no-sitemap', 'notice', 'No XML sitemap found'],
  ['no-robots-txt', 'notice', 'No robots.txt found'],
];

const hasNoindex = (directives) =>
  directives.split(/[,:]/).map((d) => d.trim().toLowerCase()).some((d) => d === 'noindex' || d === 'none');

/** Mirrors `Page::indexability` in src/model.rs. */
function indexability(p) {
  if (p.blocked_by_robots) return [false, 'blocked by robots.txt'];
  if (p.status >= 300 && p.status <= 399 && p.redirect_to) return [false, 'redirect'];
  if (p.status == null) return [false, 'request failed'];
  if (p.status !== 200) return [false, 'non-200 status'];
  if ([p.html?.meta_robots, p.x_robots_tag].filter(Boolean).some(hasNoindex)) return [false, 'noindex'];
  if (p.html?.canonical && p.html.canonical !== p.url) return [false, 'canonicalised'];
  return [true, ''];
}

/** Drop keys whose value says nothing, so the embedded JSON stays small.
 *  Zero is kept (depth 0 is the start page); counts that are usually zero are
 *  dropped where they are set, and read back as zero by the report. */
function compact(object) {
  for (const key of Object.keys(object)) {
    const v = object[key];
    if (v === undefined || v === null || v === false || v === '' || (Array.isArray(v) && v.length === 0)) delete object[key];
  }
  return object;
}

export function buildModel(report, meta) {
  const crawl = report.crawl;
  const index = new Map(crawl.pages.map((p, i) => [p.url, i]));

  // Who links to each URL (self-links aside), in the order the crawler found them.
  const inlinks = crawl.pages.map(() => new Map());
  for (const e of crawl.edges) {
    const to = index.get(e.to);
    const from = index.get(e.from);
    if (to === undefined || from === undefined || to === from) continue;
    if (!inlinks[to].has(from)) inlinks[to].set(from, [from, e.text, e.kind === 'image' ? 1 : 0, e.nofollow ? 1 : 0]);
  }

  // "Found via": a page one click closer to the start that links here, or
  // the URL that redirects here (a redirect costs no click).
  const via = crawl.pages.map((p, i) => {
    if (p.depth == null || p.depth === 0) return undefined;
    for (const from of inlinks[i].keys()) {
      const source = crawl.pages[from];
      if (source.internal && source.depth === p.depth - 1 && !source.redirect_to) return from;
    }
    const redirect = crawl.pages.findIndex((q) => q.redirect_to === p.url && q.depth === p.depth);
    return redirect >= 0 ? redirect : undefined;
  });

  const pages = crawl.pages.map((p, i) => {
    const [indexable, why] = indexability(p);
    const h = p.html;
    return compact({
      u: p.url,
      x: !p.internal,
      s: p.status,
      e: p.error,
      ct: p.content_type?.split(';')[0].trim(),
      r: p.redirect_to == null ? undefined : (index.get(p.redirect_to) ?? p.redirect_to),
      d: p.depth,
      ms: p.response_ms,
      b: p.size_bytes,
      rb: p.blocked_by_robots,
      sm: p.in_sitemap,
      xr: p.x_robots_tag,
      ix: p.internal && indexable,
      why: p.internal ? why : undefined,
      n: inlinks[i].size,
      via: via[i],
      in: [...inlinks[i].values()].slice(0, INLINK_SAMPLE),
      h: h && compact({
        t: h.title,
        tn: h.title_count === 1 ? undefined : h.title_count,
        ds: h.description,
        dn: h.description_count === 1 ? undefined : h.description_count,
        mr: h.meta_robots,
        c: h.canonical == null ? undefined : (h.canonical === p.url ? 1 : h.canonical),
        cn: h.canonical_count <= 1 ? undefined : h.canonical_count,
        h1: h.h1,
        h2: h.h2_count || undefined,
        lang: h.lang,
        vp: h.has_viewport ? undefined : 0,
        w: h.word_count,
        img: h.image_count || undefined,
        alt: h.images_missing_alt || undefined,
        ld: h.json_ld_count || undefined,
        og: h.has_open_graph ? 1 : undefined,
        mx: h.mixed_content || undefined,
        li: h.internal_links || undefined,
        le: h.external_links || undefined,
        hl: h.hreflang.length || undefined,
      }),
    });
  });

  const ruleIndex = new Map(RULES.map((r, i) => [r[0], i]));
  const issues = report.issues.map((issue) => {
    const page = index.get(issue.url);
    const row = [ruleIndex.get(issue.code), page ?? -1, issue.detail];
    if (page === undefined) row.push(issue.url);
    return row;
  });

  return {
    v: 0,
    tool: report.tool,
    version: report.version,
    seed: crawl.seed,
    // Not in crawl.json today: see README, "What crawl.json does not carry".
    started: meta.started,
    command: meta.command,
    settings: meta.settings,
    duration: crawl.duration,
    truncated: crawl.truncated,
    interrupted: crawl.interrupted,
    robots: crawl.robots,
    sitemaps: crawl.sitemaps,
    sitemap_urls: crawl.sitemap_urls,
    summary: report.summary,
    rules: RULES,
    pages,
    issues,
  };
}

/** JSON that is safe inside <script type="application/json">. */
const embed = (model) => JSON.stringify(model).replace(/</g, '\\u003c').replace(/\u2028|\u2029/g, (c) => `\\u${c.charCodeAt(0).toString(16)}`);

function main() {
  const print = process.argv.includes('--print');
  const file = path.join(root, 'mockup.html');
  let html = print ? '' : fs.readFileSync(file, 'utf8');
  for (const [key, folder] of DATASETS) {
    const report = JSON.parse(fs.readFileSync(path.join(root, 'data', folder, 'crawl.json'), 'utf8'));
    const meta = JSON.parse(fs.readFileSync(path.join(root, 'data', folder, 'meta.json'), 'utf8'));
    const json = embed(buildModel(report, meta));
    console.log(`${key}: ${report.crawl.pages.length} URLs, ${report.issues.length} issues, ${(json.length / 1024).toFixed(1)} KB embedded`);
    if (print) continue;
    const open = `<script type="application/json" id="data-${key}">`;
    const start = html.indexOf(open);
    const end = html.indexOf('</script>', start);
    if (start < 0 || end < 0) throw new Error(`mockup.html has no data block for "${key}"`);
    html = html.slice(0, start + open.length) + json + html.slice(end);
  }
  if (!print) fs.writeFileSync(file, html);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
