// The links of the doc comments to the documentation site (GUIDE.md §5, "Documentation"): each to the
// guide is a line `Guide: {@link … | …}.` before the examples, and each to the conventions one of a
// line `Conventions: {@link … | …}, {@link … | …}.` after it; both name a page and a section that
// `docs/` of the checkout has and show its heading. `npm run test:package` runs this against a copy
// of the pages. That the items of the package have their links, those of the Python package, is
// checked there (`crates/symcrys-py/tests/test_guide_links.py`).

import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readdir, readFile } from 'node:fs/promises';
import { test } from 'node:test';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
const declarations = new URL('./', new URL(manifest.exports['.'].types, packageDirectory));

const DOCS = new URL('../../../docs/', import.meta.url);
const SITE = 'https://manganite.github.io/symcrys/';
const LINK = /\{@link https:\/\/manganite\.github\.io\/symcrys\/(\S*) \| ([^}\n]+)\}/g;
const GUIDE = new RegExp(`^\\s*\\* Guide: ${LINK.source}\\.$`, 'gm');
const CONVENTIONS = new RegExp(`^\\s*\\* Conventions: ${LINK.source}(?:, ${LINK.source})*\\.$`, 'gm');

/** The heading of a place of the guide, a page or a section of it, named by the anchor that the site
 * makes of the heading (`docs/conf.py`, `myst_heading_anchors`); `undefined` where the guide has no
 * such place. */
async function headingOf(place) {
  const [page, section] = place.split('#');
  // The pages of the site lie beside each other, `docs/process/` and the sources not on it.
  if (!/^(?:[\w-]+\.html)?$/.test(page)) return undefined;
  const source = new URL((page || 'index.html').replace(/\.html$/, '.md'), DOCS);
  if (!existsSync(source)) return undefined;
  const headings = [...(await readFile(source, 'utf8')).matchAll(/^#{1,3} (.+)$/gm)].map((m) => m[1]);
  const anchor = (heading) => heading.toLowerCase().replace(/[^\p{L}\p{N}_ -]/gu, '').replaceAll(' ', '-');
  return section === undefined ? headings[0] : headings.find((h) => anchor(h) === section);
}

test('every link to the site names a place that it has, by its heading', async () => {
  let guide = 0;
  let conventions = 0;
  for (const name of (await readdir(declarations)).filter((n) => n.endsWith('.d.ts')).sort()) {
    const text = await readFile(new URL(name, declarations), 'utf8');
    for (const comment of text.match(/\/\*\*[\s\S]*?\*\//g) ?? []) {
      const guides = [...comment.matchAll(GUIDE)];
      const stated = [...comment.matchAll(CONVENTIONS)];
      const links = [...guides, ...stated].flatMap(([line]) => [...line.matchAll(LINK)]);
      assert.equal(links.length, comment.split(SITE).length - 1, `${name}: a line of its own: ${comment}`);
      assert.ok(guides.length <= 1 && stated.length <= 1, `${name}: one line of each: ${comment}`);
      if (stated.length === 1) {
        assert.ok(guides[0]?.index < stated[0].index, `${name}: the conventions after the guide: ${comment}`);
      }
      for (const { index } of [...guides, ...stated]) {
        assert.ok(index < comment.indexOf('@example'), `${name}: before the examples: ${comment}`);
      }
      for (const [, place, heading] of links) {
        assert.equal(await headingOf(place), heading, `${name}: ${place}`);
      }
      for (const [line] of stated) {
        const places = [...line.matchAll(LINK)].map(([, place]) => place);
        assert.ok(places.every((p) => /^conventions\.html(?:#|$)/.test(p)), `${name}: ${places}`);
        assert.equal(new Set(places).size, places.length, `${name}: each once: ${places}`);
      }
      guide += guides.length;
      conventions += stated.length;
    }
  }
  assert.ok(guide > 0 && conventions > 0, 'the declarations link the guide and the conventions');
});
