// Embeds the typefaces of ../fonts into ../mockup.html, as base64 inside the
// style element #report-fonts: the report is one file and opens offline.
//
//   node design/report/tools/embed-fonts.mjs            # write them into mockup.html
//   node design/report/tools/embed-fonts.mjs --fetch    # first download the files missing from fonts/
//
// No dependencies. The files are the Latin cuts that Google Fonts serves,
// kept exactly as they come. Running this twice changes nothing.

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const GOOGLE_FONTS = 'https://fonts.gstatic.com/s';

/**
 * The three cuts the report uses. The addresses carry a version, so what
 * they name does not change, and the hash proves that a file is that one.
 * To move to a newer version, take the `latin` addresses from
 * https://fonts.googleapis.com/css2?family=Barlow+Condensed:wght@700&family=Barlow:wght@500;600
 * and check that the figures are still tabular (see ../README.md).
 */
const FACES = [
  {
    family: 'Barlow Condensed', weight: 700, file: 'BarlowCondensed-Bold.latin.woff2',
    url: `${GOOGLE_FONTS}/barlowcondensed/v13/HTxwL3I-JCGChYJ8VI-L6OO_au7B46r2z3bWuQ.woff2`,
    sha256: '3787a5a419171630e6890cfa47c4da067474d005cd0ff8dc11ec090fdc3ee2b8',
  },
  {
    family: 'Barlow', weight: 500, file: 'Barlow-Medium.latin.woff2',
    url: `${GOOGLE_FONTS}/barlow/v13/7cHqv4kjgoGqM7E3_-gs51os.woff2`,
    sha256: 'cd759df8ef9efc98fee14307b4eb5ba27f08b1f8f2f3ad2872432e25c89907a8',
  },
  {
    family: 'Barlow', weight: 600, file: 'Barlow-SemiBold.latin.woff2',
    url: `${GOOGLE_FONTS}/barlow/v13/7cHqv4kjgoGqM7E30-8s51os.woff2`,
    sha256: '4b52ddd4836b592df0e4832b8286956883cdc651b015126bdd18f184b7f90cc3',
  },
];

/** Travels in every report: the licence asks for the notice to go with the fonts. */
const NOTICE = `/* Barlow 1.408, by Jeremy Tribby, cut to Latin characters by Google Fonts.
   Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
   SIL Open Font License 1.1: https://openfontlicense.org

   Written by tools/embed-fonts.mjs. The ascent and descent are those of
   Bahnschrift, the next face in the list, so a line of text sits at the same
   height with either of them. */
`;

const css = (face, bytes) => `@font-face {
  font-family: "${face.family}"; font-weight: ${face.weight}; font-display: block;
  ascent-override: 79.4%; descent-override: 20.6%; line-gap-override: 0%;
  src: url(data:font/woff2;base64,${bytes.toString('base64')}) format("woff2");
}
`;

/** The bytes of one file, downloaded first if it is missing and --fetch was given. */
async function read(face) {
  const file = path.join(root, 'fonts', face.file);
  const missing = !fs.existsSync(file);
  if (missing && !process.argv.includes('--fetch')) {
    throw new Error(`fonts/${face.file} is missing. Run again with --fetch to download it from Google Fonts.`);
  }
  let bytes;
  if (missing) {
    const res = await fetch(face.url);
    if (!res.ok) throw new Error(`${face.url} answered ${res.status}`);
    bytes = Buffer.from(await res.arrayBuffer());
  } else {
    bytes = fs.readFileSync(file);
  }
  const hash = crypto.createHash('sha256').update(bytes).digest('hex');
  if (hash !== face.sha256) throw new Error(`${missing ? face.url : `fonts/${face.file}`} is not the file expected here (sha256 ${hash})`);
  if (missing) {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, bytes);
    console.log(`fonts/${face.file}: downloaded`);
  }
  return bytes;
}

async function main() {
  const files = [];
  for (const face of FACES) files.push({ face, bytes: await read(face) });

  const mockup = path.join(root, 'mockup.html');
  const html = fs.readFileSync(mockup, 'utf8');
  const open = '<style id="report-fonts">\n';
  const start = html.indexOf(open);
  const end = html.indexOf('</style>', start);
  if (start < 0 || end < 0) throw new Error('mockup.html has no <style id="report-fonts">');
  const block = NOTICE + files.map(({ face, bytes }) => css(face, bytes)).join('');
  fs.writeFileSync(mockup, html.slice(0, start + open.length) + block + html.slice(end));

  const kb = (n) => `${(n / 1000).toFixed(1)} KB`;
  for (const { face, bytes } of files) console.log(`${face.family} ${face.weight}: ${kb(bytes.length)}`);
  console.log(`In all ${kb(files.reduce((sum, f) => sum + f.bytes.length, 0))} of fonts, ${kb(Buffer.byteLength(block))} in the report`);
}

// Nothing is written unless the three files are the expected ones.
main().catch((err) => {
  console.error(err.cause ? `${err.message}: ${err.cause.message}` : err.message);
  process.exitCode = 1;
});
