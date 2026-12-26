// The report. Everything is drawn from one embedded object, #report-data,
// written by src/report/html.rs (which describes its shape); nothing is
// fetched. The words are in TEXT, one file per language.
//
// Crawled text is always escaped: titles and URLs come from other people's
// pages. Whatever goes into innerHTML passes through esc(), said() or brk().
(() => {
'use strict';

// ------------------------------------------------------------ helpers
const $ = (sel, el = document) => el.querySelector(sel);
const ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ESC[c]);
// Words taken from the crawled site are in its language, not in the report's:
// they carry the language the page declares, so a screen reader pronounces them right.
// <bdi> keeps their writing direction from reaching the words around them.
const LANG_TAG = /^[a-z]{2,3}(-[a-z0-9]{2,8})*$/i;
const base = (tag) => tag.split('-')[0].toLowerCase();
function said(page, text) {
  const lang = page?.h?.lang;
  return `<bdi${lang && LANG_TAG.test(lang) && base(lang) !== base(TEXT.lang) ? ` lang="${esc(lang)}"` : ''}>${esc(text)}</bdi>`;
}
/** Escaped text in which `backticks` become <code>. */
const rich = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>');
/** A rule title, with the tags it names set as code. */
const titleHtml = (s) => esc(s).replace(/&lt;\/?[a-z][a-z0-9]*&gt;/g, '<code>$&</code>');
/** An escaped URL that may wrap after its separators instead of in the middle of a word. */
const brk = (s) => esc(s).replace(/\/+|\?|=|&amp;/g, '$&<wbr>');
const { num } = TEXT;
const collator = new Intl.Collator(TEXT.lang, { numeric: true, sensitivity: 'base' });
const ms = (v) => (v == null ? '' : TEXT.ms(v));
const bytes = (v) => (v == null ? '' : TEXT.bytes(v));
/** An ISO date as text, in the time zone the crawl was run in. */
function when(iso) {
  const m = /^(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)(?::\d\d(?:\.\d+)?)?(Z|[+-]\d\d:\d\d)?/.exec(iso ?? '');
  if (!m) return '';
  const z = m[6];
  const zone = !z ? '' : z === 'Z' || z.slice(1) === '00:00' ? 'UTC' : `UTC${z[0]}${+z.slice(1, 3)}${z.slice(4) === '00' ? '' : ':' + z.slice(4)}`;
  return TEXT.date({ day: +m[3], month: +m[2], year: m[1], time: `${m[4]}:${m[5]}`, zone });
}

// ------------------------------------------------------------ vocabulary
const SEV = ['error', 'warning', 'notice'];
const SEV_KEY = { error: 'err', warning: 'warn', notice: 'note' };
const SEV_SIGN = { error: 'broken', warning: 'warn', notice: 'note' };
// One shape per state, on a 16 by 16 grid. Used wherever a state is named.
const SIGNS = {
  ok: '<rect x="3.5" y="3.5" width="9" height="9"/>',
  file: '<rect x="5.5" y="5.5" width="5" height="5"/>',
  note: '<rect x="4.2" y="4.2" width="7.6" height="7.6"/>',
  redirect: '<path d="M3.6 2.6 13.6 8 3.6 13.4Z"/>',
  warn: '<path d="M8 2.2 14.4 13.4H1.6Z"/>',
  broken: '<path d="M3.2 3.2 12.8 12.8M12.8 3.2 3.2 12.8"/>',
  blocked: '<circle cx="8" cy="8" r="5.4"/><path d="M4.9 8H11.1"/>',
};
const sign = (kind) => `<svg class="sign s-${kind}" viewBox="0 0 16 16" aria-hidden="true" focusable="false">${SIGNS[kind]}</svg>`;

// The same shapes for the map, written as path data so that a row of
// thousands of URLs is a handful of <path> elements.
const SHAPES = {
  ok(x, y, p, f) { const a = Math.max(3, Math.round(p * 0.56)), o = (p - a) / 2; return `M${f(x + o)} ${f(y + o)}h${a}v${a}h${-a}z`; },
  file(x, y, p, f) { const a = Math.max(2, Math.round(p * 0.28)), o = (p - a) / 2; return `M${f(x + o)} ${f(y + o)}h${a}v${a}h${-a}z`; },
  note(x, y, p, f) { const a = f(Math.max(3, p * 0.5)), o = (p - a) / 2; return `M${f(x + o)} ${f(y + o)}h${a}v${a}h${-a}z`; },
  redirect(x, y, p, f) { return `M${f(x + p * 0.2)} ${f(y + p * 0.14)}L${f(x + p * 0.88)} ${f(y + p * 0.5)}L${f(x + p * 0.2)} ${f(y + p * 0.86)}z`; },
  warn(x, y, p, f) { return `M${f(x + p * 0.5)} ${f(y + p * 0.12)}L${f(x + p * 0.9)} ${f(y + p * 0.84)}H${f(x + p * 0.1)}z`; },
  broken(x, y, p, f) { return `M${f(x + p * 0.2)} ${f(y + p * 0.2)}L${f(x + p * 0.8)} ${f(y + p * 0.8)}M${f(x + p * 0.8)} ${f(y + p * 0.2)}L${f(x + p * 0.2)} ${f(y + p * 0.8)}`; },
  blocked(x, y, p, f) {
    const r = p * 0.31, cx = x + p / 2, cy = y + p / 2;
    return `M${f(cx - r)} ${f(cy)}a${f(r)} ${f(r)} 0 1 0 ${f(2 * r)} 0a${f(r)} ${f(r)} 0 1 0 ${f(-2 * r)} 0M${f(cx - r * 0.55)} ${f(cy)}h${f(r * 1.1)}`;
  },
};

// The two ways of marking the map. Each URL belongs to exactly one group.
const LENSES = {
  response: [
    { key: 'ok', sign: 'ok', test: (p) => p.cls === 'ok' },
    { key: 'redirect', sign: 'redirect', test: (p) => p.cls === 'redirect' },
    { key: 'broken', sign: 'broken', test: (p) => p.cls === 'broken' },
    { key: 'blocked', sign: 'blocked', test: (p) => p.cls === 'blocked' },
  ],
  issues: [
    { key: 'err', sign: 'broken', test: (p) => p.err > 0 },
    { key: 'warn', sign: 'warn', test: (p) => !p.err && p.warn > 0 },
    { key: 'note', sign: 'note', test: (p) => !p.err && !p.warn && p.note > 0 },
    { key: 'none', sign: 'ok', test: (p) => !p.w8 },
  ],
};
for (const [lens, groups] of Object.entries(LENSES)) for (const g of groups) Object.assign(g, TEXT.lenses[lens].groups[g.key]);
const markOf = (p, lens) =>
  lens === 'issues'
    ? (p.err ? 'broken' : p.warn ? 'warn' : p.note ? 'note' : p.h ? 'ok' : 'file')
    : p.cls === 'ok' ? (p.h ? 'ok' : 'file') : p.cls;

// ------------------------------------------------------------ state
let R = null; // the prepared report
const S = { lens: 'response', hlKey: null, hl: null, sheet: null };
const T = { q: '', resp: 'all', issue: 'any', kind: 'all', sort: 'issues', dir: -1, page: 0, rows: [], ruleSet: null };
const M = { pitch: 0, cols: 0, bands: [] };
const PER_PAGE = 50;

const statusText = (p) => (p.s ? `${p.s}${TEXT.reasons[p.s] ? ' ' + TEXT.reasons[p.s] : ''}` : p.rb ? TEXT.blocked : p.e ? TEXT.noAnswer : TEXT.notRequested);
const statusShort = (p) => (p.s ? String(p.s) : p.rb ? TEXT.blockedShort : p.e ? TEXT.noAnswerShort : TEXT.notRequestedShort);
const kindOf = (p) => TEXT.kinds[
  p.x ? 'external' : p.h ? 'page' : p.cls === 'redirect' ? 'redirect' : p.cls !== 'ok' || !p.ct ? 'url'
  : p.ct.startsWith('image/') ? 'image' : p.ct === 'application/pdf' ? 'pdf' : p.ct.startsWith('text/html') ? 'page' : 'file'];
/** What a row of the table says where a page would show its title. */
const aboutOf = (p) =>
  p.r != null ? TEXT.redirectsTo(typeof p.r === 'number' ? R.pages[p.r].path : short(p.r))
  : p.e ? p.e : p.rb ? TEXT.blocked : p.s >= 400 ? TEXT.reasons[p.s] ?? TEXT.errorAnswer
  : p.x || !p.ct ? kindOf(p) : TEXT.kindAndType(kindOf(p), p.ct);
const whyNot = (p) => TEXT.why[p.why] ?? p.why ?? '';
const issuesText = (p) => SEV.filter((s) => p[SEV_KEY[s]]).map((s) => TEXT.severity[s].count(p[SEV_KEY[s]])).join(', ');
const short = (u) => (u.startsWith(R.origin + '/') ? u.slice(R.origin.length) : u === R.origin ? '/' : u.replace(/^https?:\/\//, ''));
const urlButton = (i, ctx) => `<button type="button" class="url" data-page="${i}"${ctx ? ` data-ctx="${ctx}"` : ''} aria-label="${esc(R.pages[i].path)}">${brk(R.pages[i].path)}</button>`;

/** The detail of a finding: our words, the URLs it names (linked to their sheets) and words of the page. */
const detailHtml = (row) => (row[2] ?? []).map((part) =>
  typeof part === 'number' ? urlButton(part)
  : typeof part === 'string' ? esc(part)
  : Array.isArray(part) ? `<span class="u">${brk(short(part[0]))}</span>`
  : said(R.pages[row[1]], part.q)).join('');

function prepare(m) {
  const origin = new URL(m.seed).origin;
  const pages = m.pages;
  const rules = m.rules.map(([code, sev, title, ...explain], i) => ({ i, code, sev, title, explain, rows: [], pages: [] }));
  for (const p of pages) { p.err = p.warn = p.note = 0; p.iss = []; }
  for (const row of m.issues) {
    const rule = rules[row[0]];
    rule.rows.push(row);
    const p = pages[row[1]];
    if (p) { p[SEV_KEY[rule.sev]]++; p.iss.push(row); rule.pages.push(row[1]); }
  }
  R = { m, origin, pages, rules, index: new Map(), host: new URL(m.seed).host };
  const linked = new Map(), unlinked = [], external = [];
  pages.forEach((p, i) => {
    p.i = i;
    p.cls = p.rb || (!p.s && !p.e) ? 'blocked' : !p.s || p.s >= 400 ? 'broken' : p.s >= 300 ? 'redirect' : 'ok';
    p.path = short(p.u);
    p.lc = `${p.u} ${p.h?.t ?? ''}`.toLowerCase();
    p.w8 = p.err * 1e8 + p.warn * 1e4 + p.note;
    R.index.set(p.u, i);
    if (p.x) external.push(i);
    else if (p.d == null) unlinked.push(i);
    else if (linked.has(p.d)) linked.get(p.d).push(i);
    else linked.set(p.d, [i]);
  });
  // Within a row, URLs go in address order, so the folders of the site sit together.
  const byUrl = (a, b) => (pages[a].u < pages[b].u ? -1 : pages[a].u > pages[b].u ? 1 : 0);
  R.bands = [...linked.keys()].sort((a, b) => a - b).map((d) => ({
    kind: 'depth', depth: d, cells: linked.get(d).sort(byUrl),
    name: d === 0 ? TEXT.startPage : TEXT.clicksFromStart(d),
  }));
  if (unlinked.length) R.bands.push({ kind: 'unlinked', cells: unlinked.sort(byUrl), name: TEXT.unlinked.name });
  if (external.length) R.bands.push({ kind: 'external', cells: external.sort(byUrl), name: TEXT.external.name });
  R.htmlPages = pages.filter((p) => p.h).length;
  return R;
}

// ------------------------------------------------------------ masthead
/** The words that do not depend on the crawl. */
function renderWords() {
  for (const el of document.querySelectorAll('[data-t]')) el.innerHTML = TEXT.pageHtml[el.dataset.t].replace('{tool}', R.m.tool);
  for (const el of document.querySelectorAll('[data-t-label]')) el.setAttribute('aria-label', TEXT.pageLabels[el.dataset.tLabel]);
  for (const el of document.querySelectorAll('[data-t-hint]')) el.placeholder = TEXT.pageLabels[el.dataset.tHint];
}

function renderMast() {
  const { m } = R, sm = m.summary;
  const inside = R.pages.filter((p) => !p.x);
  const withErr = inside.filter((p) => p.err).length, withWarn = inside.filter((p) => p.warn).length;
  const total = inside.length;
  document.title = TEXT.documentTitle(R.host, m.tool);
  $('#m-host').textContent = R.host;
  $('#n-host').textContent = R.host;
  $('#m-date').textContent = when(m.started);
  $('#m-date').dateTime = m.started ?? '';
  $('#f-version').textContent = m.version ?? '';

  const [mark, verdict] = !total ? ['blocked', TEXT.verdictEmpty]
    : withErr ? ['broken', TEXT.verdictErrors(withErr, total)]
    : withWarn ? ['warn', TEXT.verdictWarnings(withWarn, total)]
    : ['ok', TEXT.verdictClean(total)];
  $('#m-verdict').innerHTML = `${sign(mark)}<span>${esc(verdict)}</span>`;

  const broken = sm.client_errors + sm.server_errors + sm.failed_requests;
  const files = sm.internal_urls - sm.html_pages - sm.redirects - broken - sm.blocked_by_robots;
  $('#m-lede').textContent = TEXT.lede(m.tool, m.seed, sm, broken, files, TEXT.duration(m.duration));

  const partial = $('#m-partial');
  partial.hidden = !(m.truncated || m.interrupted);
  partial.textContent = m.truncated ? TEXT.truncated(m.settings.max_pages) : m.interrupted ? TEXT.interrupted : '';

  const urlsWith = (sev) => new Set(R.rules.filter((r) => r.sev === sev).flatMap((r) => r.pages)).size;
  const passed = R.rules.filter((r) => !r.rows.length).length;
  $('#m-tally').innerHTML = SEV.map((sev) => {
    const n = sm[`${sev}s`];
    return `<li><a href="#${sev}s"${n ? '' : ' class="is-none"'}>${sign(SEV_SIGN[sev])}<b>${num(n)}</b><span>${TEXT.severity[sev].noun(n)}${n ? ` <small>${TEXT.onUrls(urlsWith(sev))}</small>` : ''}</span></a></li>`;
  }).join('') + `<li><a href="#passed">${sign('ok')}<b>${num(passed)}</b><span>${TEXT.ofChecks(R.rules.length)} <small>${TEXT.foundNothing}</small></span></a></li>`;
}

/** A long host name is set smaller so that it stays on one line; below a floor it wraps instead. */
function fitHost() {
  const h1 = $('#m-host').parentElement;
  h1.style.fontSize = '';
  h1.style.whiteSpace = 'nowrap';
  const size = parseFloat(getComputedStyle(h1).fontSize), need = h1.scrollWidth, have = h1.clientWidth;
  h1.style.whiteSpace = '';
  if (need > have && have > 0) h1.style.fontSize = `${Math.max(34, Math.floor((size * have) / need))}px`;
}

// ------------------------------------------------------------ depth map
function renderMap() {
  const host = $('#roadbook');
  host.classList.add('is-fresh');
  const deepAt = R.bands.findIndex((b) => b.kind === 'depth' && b.depth > R.m.limits.deep_clicks);
  host.innerHTML = R.bands.map((b, k) => {
    const dist = b.kind === 'depth'
      ? `<div class="band-dist"><span class="n">${b.depth}</span><span class="u">${TEXT.clicksUnit(b.depth)}</span></div>`
      : `<div class="band-dist is-text"><span class="n">${TEXT[b.kind].short}</span><span class="u">${TEXT[b.kind].unit}</span></div>`;
    return (k === deepAt ? `<p class="band-mark">${TEXT.deeper(R.m.limits.deep_clicks)}</p>` : '')
      + `<div class="band" style="--k:${k}">${dist}`
      + `<div class="band-strip" role="listbox" tabindex="${k ? -1 : 0}" data-band="${k}" aria-label="${esc(TEXT.rowLabel(b.name, b.cells.length))}" aria-describedby="map-help">`
      + `<svg focusable="false" aria-hidden="true"></svg><div class="cur" role="option" aria-selected="false"></div></div>`
      + `<div class="band-note" id="note-${k}"></div></div>`;
  }).join('');
  M.bands = [...host.querySelectorAll('.band-strip')].map((strip, k) => ({ b: R.bands[k], k, strip, svg: strip.firstElementChild, cur: strip.lastElementChild, at: 0 }));
  layoutMap();
}

/** One cell size for the whole map, so the rows can be compared by eye. */
function layoutMap() {
  const first = M.bands[0];
  if (!first) return;
  const cs = getComputedStyle(first.strip);
  const w = first.strip.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
  if (!(w > 0)) return;
  // Where the marks start inside a row, for placing the keyboard cursor over them.
  M.padX = parseFloat(cs.paddingLeft);
  M.padY = parseFloat(cs.paddingTop);
  const most = w < 420 ? 20 : 28;
  M.pitch = Math.max(6, Math.min(most, Math.floor(Math.sqrt((w * 440) / R.pages.length))));
  M.cols = Math.max(1, Math.floor(w / M.pitch));
  drawMap();
}

function drawMap() {
  drawLegend();
  const groups = LENSES[S.lens];
  for (const band of M.bands) {
    drawBand(band);
    const cells = band.b.cells;
    const noted = groups.filter((g) => g.say).map((g) => [g, cells.filter((i) => g.test(R.pages[i])).length]).filter(([, n]) => n);
    const lit = S.hl ? cells.filter((i) => S.hl.has(i)).length : 0;
    $(`#note-${band.k}`).innerHTML =
      `<b>${band.b.kind === 'depth' && band.b.depth === 0 ? TEXT.startPageShort : TEXT.urls(cells.length)}</b>`
      + `<span>${S.hl ? TEXT.shown(lit) : noted.length ? noted.map(([g, n]) => g.say(n)).join(', ') : TEXT.lenses[S.lens].quiet}</span>`;
    setCursor(band, Math.min(band.at, cells.length - 1));
  }
}

function drawBand(band) {
  const p = M.pitch, cols = M.cols, cells = band.b.cells;
  const f = (v) => Math.round(v * 10) / 10;
  const d = {};
  for (let k = 0; k < cells.length; k++) {
    const page = R.pages[cells[k]];
    const kind = markOf(page, S.lens);
    const key = S.hl && !S.hl.has(page.i) ? `${kind} dim` : kind;
    d[key] = (d[key] ?? '') + SHAPES[kind]((k % cols) * p, Math.floor(k / cols) * p, p, f);
  }
  const thin = Math.max(1.1, p * 0.11);
  const strokes = { note: thin, blocked: thin, broken: Math.max(1.6, p * 0.2), redirect: p >= 12 ? 1 : 0.6, warn: p >= 12 ? 1 : 0.6 };
  band.svg.setAttribute('width', Math.min(cells.length, cols) * p);
  band.svg.setAttribute('height', Math.ceil(cells.length / cols) * p);
  band.svg.innerHTML = Object.keys(d).sort((a, b) => b.length - a.length).map((key) => {
    const [kind, dim] = key.split(' ');
    return `<path class="m-${kind}${dim ? ' dim' : ''}" d="${d[key]}"${strokes[kind] ? ` stroke-width="${f(strokes[kind])}"` : ''}/>`;
  }).join('') + `<rect class="ring" width="${p}" height="${p}" visibility="hidden"/>`;
  band.ring = band.svg.lastElementChild;
}

function drawLegend() {
  $('#legend').innerHTML = LENSES[S.lens].map((g) => {
    const n = R.pages.filter(g.test).length;
    return n ? `<li><button type="button" class="chip" data-group="${g.key}" aria-pressed="${S.hlKey === `g:${g.key}`}">${sign(g.sign)}<span>${g.label}</span><b>${num(n)}</b></button></li>` : '';
  }).join('');
  $('#legend-note').textContent = TEXT.lenses[S.lens].note;
}

/** Show only some URLs on the map: one legend group ("g:broken") or the URLs of one check ("r:12"). */
function setHighlight(key, announce) {
  S.hlKey = key;
  S.hl = null;
  let text = '';
  if (key?.startsWith('g:')) {
    const g = LENSES[S.lens].find((x) => x.key === key.slice(2));
    S.hl = new Set(R.pages.filter(g.test).map((p) => p.i));
    text = TEXT.onlyGroup(g.label, S.hl.size);
  } else if (key?.startsWith('r:')) {
    const r = R.rules[+key.slice(2)];
    S.hl = new Set(r.pages);
    text = TEXT.onlyRule(S.hl.size, r.title);
  }
  const note = $('#map-hl');
  note.hidden = !S.hl;
  note.innerHTML = S.hl ? `<span>${titleHtml(text)}</span><button type="button" class="btn" data-clear-hl>${TEXT.showAll}</button>` : '';
  drawMap();
  if (announce) say(S.hl ? text : TEXT.showingAll);
}

function cellAt(e) {
  const strip = e.target.closest?.('.band-strip');
  if (!strip) return null;
  const band = M.bands[+strip.dataset.band];
  const box = band.svg.getBoundingClientRect();
  const col = Math.floor((e.clientX - box.left) / M.pitch), row = Math.floor((e.clientY - box.top) / M.pitch);
  if (col < 0 || col >= M.cols || row < 0) return null;
  const k = row * M.cols + col;
  return k < band.b.cells.length ? { band, k } : null;
}

/** Say which URL a mark is. `keys` is true when the keyboard cursor, not the pointer, is on it. */
let ringed = null, pointed = '', hushed = '';
function point(band, k, keys) {
  if (ringed && ringed !== band) ringed.ring.setAttribute('visibility', 'hidden');
  ringed = band;
  const tip = $('#tip');
  if (!band) { tip.hidden = true; pointed = hushed = ''; return; }
  const p = M.pitch, col = k % M.cols, row = Math.floor(k / M.cols);
  band.ring.setAttribute('x', col * p);
  band.ring.setAttribute('y', row * p);
  band.ring.setAttribute('visibility', keys ? 'hidden' : 'visible');
  // Escape puts the note of a mark away until another mark is pointed at.
  pointed = `${band.k}:${k}`;
  if (hushed === pointed) return;
  hushed = '';
  const page = R.pages[band.b.cells[k]];
  const found = SEV.filter((s) => page[SEV_KEY[s]]).map((s) => `<span>${sign(SEV_SIGN[s])} ${TEXT.severity[s].count(page[SEV_KEY[s]])}</span>`).join('');
  tip.innerHTML = `<p class="tip-s">${sign(markOf(page, 'response'))} ${esc(statusText(page))}</p><p>${esc(page.path)}</p>`
    + (page.h?.t ? `<p class="tip-t">${said(page, page.h.t)}</p>` : page.h ? `<p class="tip-t">${TEXT.noTitle}</p>` : statusText(page).includes(aboutOf(page)) ? '' : `<p class="tip-t">${esc(aboutOf(page))}</p>`)
    + (found ? `<p class="tip-i">${found}</p>` : '');
  tip.hidden = false;
  const box = band.svg.getBoundingClientRect();
  const x = box.left + col * p + p / 2, top = box.top + row * p;
  const w = tip.offsetWidth, h = tip.offsetHeight;
  tip.style.left = `${Math.max(8, Math.min(innerWidth - w - 8, x - w / 2))}px`;
  tip.style.top = `${top - h - 8 < 8 ? top + p + 8 : top - h - 8}px`;
}

function setCursor(band, k) {
  const cells = band.b.cells, p = M.pitch;
  band.at = Math.max(0, k);
  const page = R.pages[cells[band.at]];
  Object.assign(band.cur.style, {
    left: `${M.padX + (band.at % M.cols) * p}px`, top: `${M.padY + Math.floor(band.at / M.cols) * p}px`,
    width: `${p}px`, height: `${p}px`,
  });
  // One element stands for whichever URL is active. Its id alternates so that
  // assistive technology hears each move as a new active option.
  band.flip = band.flip ? 0 : 1;
  band.cur.id = `cur-${band.k}-${band.flip}`;
  band.strip.setAttribute('aria-activedescendant', band.cur.id);
  band.cur.setAttribute('aria-label', [page.path, statusText(page), issuesText(page)].filter(Boolean).join(', '));
  band.cur.setAttribute('aria-posinset', band.at + 1);
  band.cur.setAttribute('aria-setsize', cells.length);
}

/** Arrow keys inside the map. One tab stop for all of it; rows are entered with the arrows. */
function mapKey(e) {
  const strip = e.target;
  if (!strip.classList?.contains('band-strip')) return;
  const here = M.bands[+strip.dataset.band], n = here.b.cells.length, cols = M.cols, col = here.at % cols;
  const up = M.bands[here.k - 1], down = M.bands[here.k + 1];
  const inRow = (band, wanted) => Math.min(band.b.cells.length - 1, wanted);
  let to = null;
  switch (e.key) {
    case 'ArrowRight': to = here.at + 1 < n ? [here, here.at + 1] : down ? [down, 0] : null; break;
    case 'ArrowLeft': to = here.at > 0 ? [here, here.at - 1] : up ? [up, up.b.cells.length - 1] : null; break;
    case 'ArrowDown': to = here.at + cols < n ? [here, here.at + cols] : down ? [down, inRow(down, col)] : [here, n - 1]; break;
    case 'ArrowUp':
      if (here.at - cols >= 0) to = [here, here.at - cols];
      else if (up) { const last = up.b.cells.length - 1, k = Math.floor(last / cols) * cols + col; to = [up, k > last ? Math.max(0, k - cols) : k]; }
      else to = [here, 0];
      break;
    case 'Home': to = e.ctrlKey ? [M.bands[0], 0] : [here, 0]; break;
    case 'End': { const lastBand = M.bands.at(-1); to = e.ctrlKey ? [lastBand, lastBand.b.cells.length - 1] : [here, n - 1]; break; }
    case 'PageDown': to = down ? [down, inRow(down, col)] : null; break;
    case 'PageUp': to = up ? [up, inRow(up, col)] : null; break;
    case 'Enter': case ' ': e.preventDefault(); openSheet(here.b.cells[here.at], `band:${here.k}`); return;
    default: return;
  }
  e.preventDefault();
  if (!to) return;
  const [band, k] = to;
  setCursor(band, k);
  if (band !== here) { here.strip.tabIndex = -1; band.strip.tabIndex = 0; band.strip.focus(); }
  band.cur.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  point(band, k, true);
}

// ------------------------------------------------------------ what to fix
const SHOW_FIRST = 10, SHOW_MORE = 100;

function renderFix() {
  const found = R.rules.filter((r) => r.rows.length), quiet = R.rules.filter((r) => !r.rows.length);
  $('#fix-lede').textContent = TEXT.fixLede(R.rules.length, found.length);
  $('#fix-body').innerHTML = SEV.map((sev) => {
    const rules = found.filter((r) => r.sev === sev);
    const finds = rules.reduce((sum, r) => sum + r.rows.length, 0);
    const urls = new Set(rules.flatMap((r) => r.pages)).size;
    const line = rules.length
      ? `${TEXT.findingsOn(finds, urls)} ${TEXT.severity[sev].about}`
      : TEXT.allClean[sev](R.rules.filter((r) => r.sev === sev).length);
    return `<div class="sev${rules.length ? '' : ' is-none'}" id="${sev}s"><div class="sev-head"><h3>${sign(SEV_SIGN[sev])}${TEXT.severity[sev].title}</h3><p>${line}</p></div>`
      + rules.map((r) =>
        `<details class="rule" id="rule-${r.code}" data-rule="${r.i}"><summary><span class="rule-title">${titleHtml(r.title)}</span>`
        + `<span class="rule-count">${TEXT.urls(r.rows.length)}</span><code class="rule-code">${r.code}</code></summary><div class="rule-body"></div></details>`).join('')
      + '</div>';
  }).join('')
  + (quiet.length
    ? `<div class="sev"><details class="rule passed" id="passed"><summary><span class="rule-title">${TEXT.quietChecks(quiet.length)}</span></summary>`
      + `<ul>${quiet.map((r) => `<li>${sign('ok')}<span>${titleHtml(r.title)}</span></li>`).join('')}</ul></details></div>`
    : '');
}

/** The inside of a check is built the first time it is opened. */
function fillRule(det) {
  const body = det.querySelector('.rule-body');
  if (!body || body.childElementCount) return;
  const r = R.rules[+det.dataset.rule];
  const [what, why, fix] = r.explain;
  const urls = new Set(r.pages).size;
  const wide = urls >= 10 && urls >= R.htmlPages * 0.8;
  body.innerHTML =
    `<dl class="explain"><div><dt>${TEXT.meaning}</dt><dd>${rich(what)}</dd></div><div><dt>${TEXT.whyItMatters}</dt><dd>${rich(why)}</dd></div><div><dt>${TEXT.howToFix}</dt><dd>${rich(fix)}</dd></div></dl>`
    + (wide ? `<p class="sitewide">${TEXT.widespread(urls, R.htmlPages)}</p>` : '')
    + (urls
      ? `<div class="actions"><button type="button" class="btn" data-hl-rule="${r.i}">${TEXT.showOnMap}</button>`
        + `<button type="button" class="btn" data-table-rule="${r.i}">${TEXT.listInTable}</button>`
        + `<button type="button" class="btn" data-copy-rule="${r.i}">${TEXT.copyUrls(urls)}</button></div>`
      : '')
    + '<ul class="finds"></ul><div class="more"></div>';
  addFinds(det, SHOW_FIRST);
}

function addFinds(det, howMany) {
  const r = R.rules[+det.dataset.rule], ul = det.querySelector('.finds'), have = ul.childElementCount;
  ul.insertAdjacentHTML('beforeend', r.rows.slice(have, have + howMany).map((row) =>
    `<li>${row[1] >= 0 ? urlButton(row[1], `rule:${r.i}`) : `<span class="u">${esc(row[3] ?? '')}</span>`}<span class="detail">${detailHtml(row)}</span></li>`).join(''));
  const now = ul.childElementCount, left = r.rows.length - now;
  det.querySelector('.more').innerHTML = left > 0
    ? `<button type="button" class="btn" data-more>${TEXT.showMore(Math.min(SHOW_MORE, left))}</button><span>${TEXT.shownOf(now, r.rows.length)}<span class="print-only"> ${TEXT.allInCsvHtml}</span></span>`
    : '';
}

// ------------------------------------------------------------ all URLs
// `val` is what a column sorts by. URLs with no value go last in both directions.
const byText = (a, b) => (a < b ? -1 : a > b ? 1 : 0), byNumber = (a, b) => a - b;
const COLS = [
  { key: 'url', val: (p) => p.u, cmp: byText },
  { key: 'status', val: (p) => p.s, cmp: byNumber },
  { key: 'depth', num: true, val: (p) => p.d, cmp: byNumber },
  { key: 'index', val: (p) => (p.x || (!p.h && p.cls === 'ok') ? null : p.ix ? 0 : 1), cmp: byNumber },
  { key: 'title', val: (p) => p.h?.t, cmp: collator.compare },
  { key: 'issues', first: -1, val: (p) => p.w8, cmp: byNumber },
  { key: 'ms', num: true, first: -1, val: (p) => p.ms, cmp: byNumber },
  { key: 'inl', num: true, first: -1, val: (p) => p.n ?? 0, cmp: byNumber },
].map((c) => ({ ...c, ...TEXT.columns[c.key] }));

function renderTableTools() {
  $('#t-resp').innerHTML = [{ key: 'all', label: TEXT.all, test: () => true }, ...LENSES.response].map((g) => {
    const n = R.pages.filter(g.test).length;
    return n ? `<button type="button" class="chip" data-resp="${g.key}">${g.sign ? sign(g.sign) : ''}<span>${g.label}</span><b>${num(n)}</b></button>` : '';
  }).join('');
  const found = R.rules.filter((r) => r.pages.length);
  $('#t-issue').innerHTML =
    ['any', 'err', 'warn', 'note', 'none'].map((key) => `<option value="${key}">${TEXT.issueFilter[key]}</option>`).join('')
    + (found.length ? `<optgroup label="${TEXT.issueFilter.oneCheck}">${found.map((r) => `<option value="r:${r.i}">${esc(r.title)} (${num(new Set(r.pages).size)})</option>`).join('')}</optgroup>` : '');
  $('#t-kind').innerHTML = ['all', 'page', 'file', ...(R.pages.some((p) => p.x) ? ['ext'] : [])]
    .map((key) => `<option value="${key}">${TEXT.kindFilter[key]}</option>`).join('');
  $('#t-head').innerHTML = COLS.map((c) =>
    `<th scope="col" class="col-${c.key}${c.num ? ' num' : ''}"><button type="button" data-sort="${c.key}" aria-description="${TEXT.sortable}">${c.label}</button></th>`).join('');
  syncTableTools();
}

/** Make the controls say what the filters are. */
function syncTableTools() {
  $('#t-q').value = T.q;
  $('#t-issue').value = T.issue;
  $('#t-kind').value = T.kind;
  for (const chip of $('#t-resp').children) chip.setAttribute('aria-pressed', chip.dataset.resp === T.resp);
  for (const th of $('#t-head').children) {
    if (th.firstElementChild.dataset.sort === T.sort) th.setAttribute('aria-sort', T.dir > 0 ? 'ascending' : 'descending');
    else th.removeAttribute('aria-sort');
  }
}

function rowHtml(p) {
  const [about, quiet] = p.h ? (p.h.t ? [said(p, p.h.t), false] : [TEXT.noTitle, true]) : [esc(aboutOf(p)), true];
  const indexable = p.x || (!p.h && p.cls === 'ok') ? '' : p.ix ? TEXT.yes : `${TEXT.no}<span class="sub">${esc(whyNot(p))}</span>`;
  const found = SEV.filter((s) => p[SEV_KEY[s]]).map((s) =>
    `<span class="iss">${sign(SEV_SIGN[s])}${num(p[SEV_KEY[s]])}<span class="vh"> ${TEXT.severity[s].noun(p[SEV_KEY[s]])}</span></span>`).join('');
  return `<tr data-row="${p.i}"><td class="col-url">${urlButton(p.i, 'table')}<span class="sub only-narrow">${about}</span></td>`
    + `<td class="col-status"><span class="st">${sign(markOf(p, 'response'))}${esc(statusShort(p))}</span></td>`
    + `<td class="col-depth num">${p.d ?? ''}</td><td class="col-index">${indexable}</td>`
    + `<td class="col-title">${quiet ? `<span class="sub">${about}</span>` : about}</td>`
    + `<td class="col-issues">${found}</td><td class="col-ms num">${ms(p.ms)}</td><td class="col-inl num">${num(p.n ?? 0)}</td></tr>`;
}

function renderTable() {
  const q = T.q.trim().toLowerCase();
  const kind = { all: () => true, page: (p) => !!p.h, file: (p) => !p.x && !p.h && p.cls === 'ok', ext: (p) => !!p.x }[T.kind];
  const issue = { any: () => true, err: (p) => p.err > 0, warn: (p) => p.warn > 0, note: (p) => p.note > 0, none: (p) => !p.w8 }[T.issue]
    ?? ((p) => T.ruleSet.has(p.i));
  const col = COLS.find((c) => c.key === T.sort);
  T.rows = R.pages
    .filter((p) => (T.resp === 'all' || p.cls === T.resp) && kind(p) && issue(p) && (!q || p.lc.includes(q)))
    .sort((a, b) => {
      const x = col.val(a), y = col.val(b);
      return (x == null || y == null ? (x == null) - (y == null) : T.dir * col.cmp(x, y)) || byText(a.u, b.u);
    });
  const n = T.rows.length, all = R.pages.length, pages = Math.max(1, Math.ceil(n / PER_PAGE));
  T.page = Math.max(0, Math.min(T.page, pages - 1));
  const from = T.page * PER_PAGE, shown = T.rows.slice(from, from + PER_PAGE);
  $('#t-body').innerHTML = shown.map(rowHtml).join('');
  $('#t-table').hidden = !n;
  $('#t-empty').hidden = !!n;
  $('#t-status').textContent = !n ? ''
    : TEXT.tableStatus(n, all, n > PER_PAGE ? from + 1 : 0, from + shown.length, col.label, T.dir > 0 ? col.asc : col.desc);
  $('.pager').hidden = pages < 2;
  $('#t-prev').disabled = T.page === 0;
  $('#t-next').disabled = T.page >= pages - 1;
  $('#t-page').textContent = TEXT.pageOf(T.page + 1, pages);
}

function resetTable(over = {}) {
  Object.assign(T, { q: '', resp: 'all', issue: 'any', kind: 'all', page: 0, ruleSet: null }, over);
  if (T.issue.startsWith('r:')) T.ruleSet = new Set(R.rules[+T.issue.slice(2)].pages);
  syncTableTools();
  renderTable();
}

// ------------------------------------------------------------ about this crawl
function renderAbout() {
  const { m } = R, st = m.settings, sm = m.summary, A = TEXT.about;
  const facts = (rows) => `<dl class="facts">${rows.filter(Boolean).map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl>`;
  const filter = (a) => (a.length ? a.map(esc).join(', ') : A.noFilter);
  const answer = (s) => (s ? String(s) : A.noAnswer);
  const files = [
    [A.robots, m.robots ? `${answer(m.robots.status)}${m.robots.crawl_delay_secs ? `, ${A.crawlDelay(num(m.robots.crawl_delay_secs))}` : ''}` : TEXT.notRequested],
    ...m.sitemaps.map((s) => [
      esc(short(s.url)),
      `${answer(s.status)}, ${s.error ? esc(s.error) : s.is_index ? A.sitemapIndex(s.entries) : TEXT.urls(s.entries)}`,
    ]),
    [A.urlsInSitemaps, num(m.sitemap_urls)],
  ];
  $('#about-body').innerHTML = [
    [A.crawl, facts([
      [A.startUrl, `<span class="u">${brk(m.seed)}</span>`],
      [A.started, esc(when(m.started))],
      [A.took, TEXT.duration(m.duration)],
      [A.urlsFound, A.urlsFoundValue(sm.internal_urls, sm.external_urls_checked)],
      [A.ranToTheEnd, m.truncated ? A.stoppedAtLimit(st.max_pages) : m.interrupted ? A.wasInterrupted : TEXT.yes],
    ])],
    [A.settings, facts([
      [A.concurrency, num(st.concurrency)],
      [A.delay, st.delay_ms ? `${num(st.delay_ms)}\u00a0ms` : TEXT.none],
      [A.maxPages, num(st.max_pages)],
      [A.maxDepth, st.max_depth == null ? TEXT.none : A.maxDepthValue(st.max_depth)],
      [A.timeout, A.timeoutValue(st.timeout_secs)],
      [A.robots, st.respect_robots ? A.obeyed : A.ignored],
      [A.sitemaps, st.use_sitemaps ? A.read : A.notRead],
      [A.external, st.check_external ? A.checked : A.notChecked],
      [A.subdomains, st.include_subdomains ? A.crawled : A.notCrawled],
      [A.include, filter(st.include)],
      [A.exclude, filter(st.exclude)],
      [A.userAgent, `<span class="u">${brk(st.user_agent)}</span>`],
      st.credentials && [A.access, A.credentials],
    ])],
    [A.files, facts(files)],
    [A.howToRead, `<ul>${A.notes(m.limits).map((note) => `<li>${note}</li>`).join('')}</ul>`],
    [A.again, `<p>${A.command}</p><pre><code>${esc(m.command)}</code></pre><p>${A.madeWithHtml(esc(m.tool), esc(m.version))}</p>`],
  ].map(([title, body]) => `<div><h3>${title}</h3>${body}</div>`).join('');
}

// ------------------------------------------------------------ the sheet of one URL
function openSheet(i, ctx, from) {
  point(null);
  let list = ctx === 'table' ? T.rows.map((p) => p.i)
    : ctx?.startsWith('rule:') ? [...new Set(R.rules[+ctx.slice(5)].pages)]
    : ctx?.startsWith('band:') ? R.bands[+ctx.slice(5)].cells : [i];
  if (!list.includes(i)) list = [i];
  const where = list.length < 2 ? '' : ctx === 'table' ? TEXT.sheet.inTable : ctx.startsWith('rule:') ? TEXT.sheet.withFinding : TEXT.sheet.inRow;
  S.sheet = { list, pos: list.indexOf(i), where, back: from ?? null };
  const dialog = $('#sheet');
  if (dialog.open) { drawSheet(); $('#sheet-h').focus(); } else { dialog.showModal(); drawSheet(); }
}

/** Where a redirect leads, hop by hop. */
function hops(p) {
  const out = [], seen = new Set([p.i]);
  let cur = p, loop = false;
  while (cur?.r != null && out.length < 12) {
    out.push(cur.r);
    if (typeof cur.r !== 'number') break;
    if (seen.has(cur.r)) { loop = true; break; }
    seen.add(cur.r);
    cur = R.pages[cur.r];
  }
  return `<ol class="trail">${out.map((to, k) => `<li><span>${k + 1}</span><span>${typeof to === 'number'
    ? `${urlButton(to)} <span class="detail">${esc(statusShort(R.pages[to]))}</span>` : `<span class="u">${esc(to)}</span>`}</span></li>`).join('')}</ol>`
    + (loop ? `<p>${TEXT.sheet.loop}</p>` : '');
}

/** The URLs that redirect to one that no page links to: the way it was reached. */
const REDIRECTING_MAX = 12;
const redirectingTo = (p) => (p.n ? [] : R.pages.filter((q) => q.r === p.i && q !== p));

function sheetBody(p) {
  const h = p.h, W = TEXT.sheet;
  const facts = (rows) => `<dl class="facts">${rows.filter((r) => r && r[1] !== '' && r[1] != null).map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl>`;
  const aside = (text) => ` <span class="detail">${text}</span>`;
  // Very long texts come cut, with their real length next to them.
  const quoted = (text, length, tags) => `${said(p, text)}${aside(W.characters(length ?? [...text].length))}${tags ? aside(tags) : ''}`;
  const out = [`<h2>${p.iss.length ? W.findings(p.iss.length) : W.nothing}</h2>`];
  if (p.iss.length) {
    out.push(`<ul class="sheet-issues">${p.iss.map((row) => {
      const r = R.rules[row[0]], detail = detailHtml(row);
      return `<li>${sign(SEV_SIGN[r.sev])}<div><p><b>${titleHtml(r.title)}</b><span class="vh"> (${TEXT.severity[r.sev].noun(1)})</span></p>`
        + (detail ? `<p class="detail">${detail}</p>` : '')
        + `<p>${rich(r.explain[2])}</p>`
        + (r.rows.length > 1 ? `<p><button type="button" class="linkbtn" data-goto-rule="${r.i}">${W.seeAll(r.rows.length)}</button></p>` : '')
        + '</div></li>';
    }).join('')}</ul>`);
  }

  out.push(`<h2>${W.answer}</h2>`, facts([
    [W.status, esc(statusText(p))],
    p.e && [W.error, esc(p.e)],
    [W.contentType, esc(p.ct ?? '')],
    [W.responseTime, ms(p.ms)],
    [W.size, bytes(p.b)],
  ]));
  if (p.r != null) out.push(`<p>${W.redirectsTo}</p>`, hops(p));

  if (!p.x) {
    out.push(`<h2>${W.indexing}</h2>`, facts([
      [W.indexable, h || p.cls !== 'ok' ? (p.ix ? TEXT.yes : W.notBecause(esc(whyNot(p)))) : W.notAPage],
      [W.robots, p.rb ? W.robotsForbids : W.robotsAllows],
      [W.inSitemap, p.sm ? TEXT.yes : TEXT.no],
      h && [W.canonical, h.c == null ? TEXT.none : (h.c === 1 ? W.thisUrl : R.index.has(h.c) ? urlButton(R.index.get(h.c)) : `<span class="u">${esc(h.c)}</span>`) + (h.cn ? aside(W.canonicalTags(h.cn)) : '')],
      h && [W.metaRobots, esc(h.mr ?? TEXT.none)],
      p.s && [W.robotsHeader, esc(p.xr ?? TEXT.none)],
    ]));
  }
  if (h) {
    out.push(`<h2>${W.content}</h2>`, facts([
      [W.title, h.t ? quoted(h.t, h.tl, h.tn > 1 && W.titleTags(h.tn)) : TEXT.none],
      [W.description, h.ds ? quoted(h.ds, h.dl, h.dn > 1 && W.descriptionTags(h.dn)) : TEXT.none],
      [W.heading, h.h1?.length ? h.h1.map((t) => said(p, t)).join('<br>') + (h.hn ? `<br>…${aside(W.headings(h.hn))}` : '') : TEXT.none],
      [W.subheadings, W.subheadingsValue(h.h2 ?? 0)],
      [W.language, esc(h.lang ?? W.notDeclared)],
      [W.viewport, h.vp === 0 ? W.notSet : W.set],
      [W.words, num(h.w ?? 0)],
      [W.images, h.img ? W.imagesValue(h.img, h.alt) : TEXT.none],
      [W.structuredData, h.ld ? W.jsonLd(h.ld) : TEXT.none],
      [W.openGraph, h.og ? W.present : W.missing],
      h.hl && [W.hreflang, W.alternates(h.hl)],
      h.mx && [W.insecure, num(h.mx)],
    ]));
  }

  const redirecting = redirectingTo(p);
  out.push(`<h2>${W.links}</h2>`, facts([
    !p.x && [W.clicks, p.d ?? W.notLinked],
    [W.linkedFrom, redirecting.length ? W.onlyRedirected : W.pages(p.n ?? 0)],
    h && [W.linksOut, W.linksOutValue(h.li ?? 0, h.le ?? 0)],
  ]));
  const way = [];
  for (let cur = p, guard = 0; cur.via != null && guard < 40; guard++) { cur = R.pages[cur.via]; way.unshift(cur); }
  if (way.length) {
    out.push(`<p>${W.way}</p>`,
      `<ol class="trail">${[...way, p].map((q) => `<li><span>${q.d ?? ''}</span>${q === p ? `<b class="u">${esc(p.path)}</b>` : urlButton(q.i)}</li>`).join('')}</ol>`);
  }
  if (redirecting.length) {
    const first = redirecting.slice(0, REDIRECTING_MAX);
    out.push(`<p>${W.redirecting(first.length, redirecting.length)}</p>`,
      `<ul class="sheet-list">${first.map((q) => `<li>${urlButton(q.i)}<span class="detail">${esc(statusText(q))}</span></li>`).join('')}</ul>`);
  }
  if (p.in?.length) {
    out.push(`<p>${W.linking(p.in.length, p.n)}</p>`,
      `<ul class="sheet-list">${p.in.map(([from, text, image, nofollow]) =>
        `<li>${urlButton(from)}<span class="detail">${image ? W.asImage : text ? W.withTextHtml(said(R.pages[from], text)) : W.withNoText}${nofollow ? `, ${W.nofollow}` : ''}</span></li>`).join('')}</ul>`);
  }
  return out.join('');
}

function drawSheet(stepped) {
  const { list, pos, where, back } = S.sheet;
  const p = R.pages[list[pos]];
  const kind = kindOf(p);
  $('#sheet-status').innerHTML = `${sign(markOf(p, 'response'))}<b>${esc(statusText(p))}</b>${kind === TEXT.kinds.url ? '' : `<span>${esc(kind)}</span>`}`;
  $('#sheet-h').innerHTML = brk(p.u);
  $('#sheet-h').setAttribute('aria-label', p.u); // the exact URL: the wrapping points above read as spaces
  const link = $('#sheet-open');
  if (/^https?:\/\//i.test(p.u)) link.href = p.u; else link.removeAttribute('href');
  const body = $('#sheet-body');
  body.innerHTML = sheetBody(p);
  body.scrollTop = 0;
  $('#sheet-prev').disabled = pos === 0;
  $('#sheet-next').disabled = pos >= list.length - 1;
  $('#sheet-prev').hidden = $('#sheet-next').hidden = list.length < 2;
  $('#sheet-pos').innerHTML = list.length > 1 ? `${stepped ? `<span class="vh">${esc(p.path)}. </span>` : ''}${TEXT.sheet.position(pos + 1, list.length, where)}` : '';
  const backTo = $('#sheet-back');
  backTo.hidden = !back;
  backTo.textContent = back ? TEXT.sheet.backTo(R.pages[back.list[back.pos]].path) : '';
  $('.sheet-foot').hidden = list.length < 2 && !back;
}

// ------------------------------------------------------------ behaviour
/** Tell assistive technology. While the sheet is open the page behind it is inert, so it has its own region. */
const say = (text) => {
  const live = $('#sheet').open ? $('#sheet-live') : $('#live');
  live.textContent = '';
  requestAnimationFrame(() => { live.textContent = text; });
};

async function copy(text, button, done) {
  const label = button.textContent;
  try {
    await navigator.clipboard.writeText(text);
    button.textContent = done;
    say(done);
  } catch {
    button.textContent = TEXT.cannotCopy;
    say(TEXT.cannotCopy);
  }
  setTimeout(() => { button.textContent = label; }, 1800);
}

function goTo(target, focus) {
  target.scrollIntoView({ block: 'start' });
  focus?.focus({ preventScroll: true });
}

function onClick(e) {
  // A link to a folded part of the page (the checks that found nothing) unfolds it.
  const link = e.target.closest('a[href^="#"]');
  if (link) { const to = document.getElementById(link.hash.slice(1)); if (to?.matches('details')) to.open = true; return; }
  const t = e.target.closest('button');
  if (!t) {
    // Anywhere on a row of the table opens its sheet. The URL in the row is the button that does it from the keyboard.
    const row = e.target.closest('#t-body tr');
    if (row && getSelection().isCollapsed) openSheet(+row.dataset.row, 'table');
    return;
  }
  const d = t.dataset;
  if (d.page != null) return openSheet(+d.page, d.ctx, t.closest('#sheet') ? S.sheet : null);

  // depth map
  if (d.group) {
    setHighlight(S.hlKey === `g:${d.group}` ? null : `g:${d.group}`, true);
    return $(`#legend [data-group="${d.group}"]`)?.focus();
  }
  if ('clearHl' in d) { setHighlight(null, true); return $('#legend button')?.focus(); }

  // what to fix
  if (d.hlRule) { setHighlight(`r:${d.hlRule}`, true); return goTo($('#map'), $('#map-hl')); }
  if (d.tableRule) { resetTable({ issue: `r:${d.tableRule}` }); return goTo($('#urls'), $('#t-issue')); }
  if (d.copyRule) {
    const urls = [...new Set(R.rules[+d.copyRule].pages)].map((i) => R.pages[i].u);
    return copy(urls.join('\n'), t, TEXT.copied(urls.length));
  }
  if ('more' in d) {
    const det = t.closest('details');
    addFinds(det, SHOW_MORE);
    return (det.querySelector('[data-more]') ?? det.querySelector('.finds li:last-child .url'))?.focus();
  }

  // table
  if (d.resp) { T.resp = d.resp; T.page = 0; syncTableTools(); return renderTable(); }
  if (d.sort) {
    const col = COLS.find((c) => c.key === d.sort);
    T.dir = T.sort === d.sort ? -T.dir : col.first ?? 1;
    T.sort = d.sort;
    T.page = 0;
    syncTableTools();
    return renderTable();
  }
  if (t.id === 't-prev' || t.id === 't-next') {
    T.page += t.id === 't-next' ? 1 : -1;
    renderTable();
    return $('#t-status').scrollIntoView({ block: 'start' });
  }
  if (t.id === 't-clear') { resetTable(); return $('#t-q').focus(); }

  // sheet
  if (t.id === 'sheet-close') return $('#sheet').close();
  if (t.id === 'sheet-prev' || t.id === 'sheet-next') {
    S.sheet.pos += t.id === 'sheet-next' ? 1 : -1;
    drawSheet(true);
    if (t.disabled) $(t.id === 'sheet-next' ? '#sheet-prev' : '#sheet-next').focus();
    return;
  }
  if (t.id === 'sheet-copy') return copy($('#sheet-h').textContent, t, TEXT.copied(1));
  if (t.id === 'sheet-back') { S.sheet = S.sheet.back; drawSheet(); return $('#sheet-h').focus(); }
  if (d.gotoRule) {
    const det = $(`#rule-${R.rules[+d.gotoRule].code}`);
    $('#sheet').close();
    det.open = true;
    fillRule(det);
    return goTo(det, det.querySelector('summary'));
  }
}

let bound = false;
function bind() {
  if (bound) return;
  bound = true;
  document.addEventListener('click', onClick);
  for (const radio of document.querySelectorAll('input[name="lens"]')) {
    radio.addEventListener('change', () => { S.lens = radio.value; setHighlight(null); });
  }

  const road = $('#roadbook');
  road.addEventListener('pointermove', (e) => { const c = e.pointerType === 'touch' ? null : cellAt(e); point(c?.band ?? null, c?.k); });
  road.addEventListener('pointerleave', () => point(null));
  road.addEventListener('click', (e) => {
    const c = cellAt(e);
    if (!c) return;
    setCursor(c.band, c.k);
    for (const band of M.bands) band.strip.tabIndex = band === c.band ? 0 : -1;
    openSheet(c.band.b.cells[c.k], `band:${c.band.k}`);
  });
  road.addEventListener('keydown', mapKey);
  road.addEventListener('focusin', (e) => {
    const strip = e.target.closest('.band-strip');
    if (strip?.matches(':focus-visible')) { const band = M.bands[+strip.dataset.band]; point(band, band.at, true); }
  });
  road.addEventListener('focusout', () => point(null));
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && !$('#tip').hidden) { $('#tip').hidden = true; hushed = pointed; }
  });
  // An embedded typeface can be ready after the first measurements.
  document.fonts.addEventListener('loadingdone', relayout);
  const nav = $('.secnav');
  new ResizeObserver(() => document.documentElement.style.setProperty('--nav-h', `${nav.offsetHeight}px`)).observe(nav);
  let frame = 0;
  new ResizeObserver(() => { cancelAnimationFrame(frame); frame = requestAnimationFrame(() => { if (R) relayout(); }); }).observe(road);

  $('#fix-body').addEventListener('toggle', (e) => { if (e.target.open) fillRule(e.target); }, true);

  $('#t-q').addEventListener('input', (e) => { T.q = e.target.value; T.page = 0; renderTable(); });
  $('#t-issue').addEventListener('change', (e) => {
    T.issue = e.target.value;
    T.ruleSet = T.issue.startsWith('r:') ? new Set(R.rules[+T.issue.slice(2)].pages) : null;
    T.page = 0;
    renderTable();
  });
  $('#t-kind').addEventListener('change', (e) => { T.kind = e.target.value; T.page = 0; renderTable(); });

  // Pressing outside the sheet closes it, also where closedby="any" is not supported yet.
  const dialog = $('#sheet');
  dialog.addEventListener('click', (e) => { if (e.target === dialog) dialog.close(); });

  // On paper every check with findings is open, with its first URLs.
  addEventListener('beforeprint', () => {
    for (const det of document.querySelectorAll('#fix-body details')) { det.dataset.was = det.open ? '1' : ''; det.open = true; fillRule(det); }
  });
  addEventListener('afterprint', () => {
    for (const det of document.querySelectorAll('#fix-body details')) det.open = det.dataset.was === '1';
  });
}

function relayout() {
  fitHost();
  const first = M.bands[0];
  if (!first) return;
  const before = `${M.pitch}/${M.cols}`;
  const cs = getComputedStyle(first.strip);
  const w = first.strip.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
  if (!(w > 0)) return;
  const pitch = Math.max(6, Math.min(w < 420 ? 20 : 28, Math.floor(Math.sqrt((w * 440) / R.pages.length))));
  if (before !== `${pitch}/${Math.max(1, Math.floor(w / pitch))}`) layoutMap();
}

prepare(JSON.parse($('#report-data').textContent));
renderWords();
bind();
renderMast();
fitHost();
renderMap();
renderFix();
renderTableTools();
renderTable();
renderAbout();
})();
