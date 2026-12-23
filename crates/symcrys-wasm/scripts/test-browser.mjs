// Loads the package in a browser: `npm run test:browser`. Packs the built package, or takes the
// tarball given as the argument, installs it into an empty project, and opens the page
// `tests/browser/index.html` there in a headless Chrome or Chromium twice:
//   - bundled by Vite without a configuration;
//   - unbundled, the package found by an import map, as from a CDN.
// The page sends what the package answers in it (`tests/browser/answers.js`) to the server of this
// script, which compares it with what the installed package answers in Node.
//
// The browser is the program that `CHROME` names, or the first of `google-chrome`, `chromium` and
// `chromium-browser` that runs.

import assert from 'node:assert/strict';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { copyFile, cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { extname, join, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';

/** The time a page has to answer, in milliseconds. */
const PATIENCE = 60_000;

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.wasm': 'application/wasm',
};

const packageDirectory = fileURLToPath(new URL('..', import.meta.url));

/** The first program that runs, of the one that `CHROME` names or the usual names. */
function findBrowser() {
  const names = process.env.CHROME
    ? [process.env.CHROME]
    : ['google-chrome', 'chromium', 'chromium-browser'];
  const found = names.find((name) => spawnSync(name, ['--version']).status === 0);
  assert.ok(found, `no browser runs: ${names.join(', ')}; name one by CHROME`);
  return found;
}

/** Installs the package into the empty project `project`, with the page beside it. */
async function install(project, tarball) {
  const archive = join(project, 'symcrys.tgz');
  if (tarball === undefined) {
    const [{ filename }] = JSON.parse(
      execFileSync('npm', ['pack', '--json', '--pack-destination', project], {
        cwd: packageDirectory,
        encoding: 'utf8',
      }),
    );
    await copyFile(join(project, filename), archive);
  } else {
    await copyFile(tarball, archive);
  }
  await writeFile(join(project, 'package.json'), '{ "private": true, "type": "module" }\n');
  execFileSync('npm', ['install', '--silent', '--no-audit', '--no-fund', './symcrys.tgz'], {
    cwd: project,
    stdio: 'inherit',
  });
  await cp(join(packageDirectory, 'tests/browser'), project, { recursive: true });
}

/** What the page `page` of the directory `root` sends when `browser` opens it. */
async function answersOf(browser, root, page) {
  const refused = [];
  let answer;
  const answered = new Promise((done) => (answer = done));
  const server = createServer(async (request, response) => {
    const { pathname } = new URL(request.url, 'http://localhost');
    if (request.method === 'POST' && pathname === '/answers') {
      const parts = [];
      for await (const part of request) parts.push(part);
      response.end();
      answer(Buffer.concat(parts).toString('utf8'));
      return;
    }
    const file = resolve(root, `.${decodeURIComponent(pathname)}`);
    try {
      assert.ok(file.startsWith(root + sep));
      const body = await readFile(file);
      response.writeHead(200, { 'Content-Type': TYPES[extname(file)] ?? 'text/plain' });
      response.end(body);
    } catch {
      if (pathname !== '/favicon.ico') refused.push(pathname);
      response.writeHead(404).end();
    }
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  const profile = await mkdtemp(join(tmpdir(), 'symcrys-browser-profile-'));
  const chrome = spawn(
    browser,
    [
      '--headless',
      '--disable-gpu',
      '--no-first-run',
      `--user-data-dir=${profile}`,
      `http://127.0.0.1:${server.address().port}/${page}`,
    ],
    { stdio: ['ignore', 'ignore', 'pipe'] },
  );
  let log = '';
  chrome.stderr.on('data', (data) => (log += data));
  const ended = new Promise((done) => chrome.once('close', done));
  let timer;
  try {
    return await Promise.race([
      answered,
      ended.then((code) => {
        throw new Error(`the browser ended with ${code} before the page answered\n${log}`);
      }),
      new Promise((_, fail) => {
        timer = setTimeout(() => {
          const missing = refused.length > 0 ? `; not found: ${refused.join(', ')}` : '';
          fail(new Error(`${page} did not answer within ${PATIENCE / 1000} s${missing}\n${log}`));
        }, PATIENCE);
      }),
    ]);
  } finally {
    clearTimeout(timer);
    chrome.kill();
    await ended;
    server.closeAllConnections();
    server.close();
    await rm(profile, { recursive: true, force: true, maxRetries: 5 });
  }
}

const browser = findBrowser();
const project = await mkdtemp(join(tmpdir(), 'symcrys-browser-'));
try {
  await install(project, process.argv[2]);
  const { answers } = await import(pathToFileURL(join(project, 'answers.js')).href);
  const expected = JSON.parse(answers());

  await build({ root: project, configFile: false, logLevel: 'warn' });
  const bundled = await answersOf(browser, join(project, 'dist'), 'index.html');

  const installed = 'node_modules/symcrys';
  const manifest = JSON.parse(await readFile(join(project, installed, 'package.json'), 'utf8'));
  const entry = new URL(manifest.exports['.'].default, `http://localhost/${installed}/`).pathname;
  const map = `<script type="importmap">{ "imports": { "symcrys": "${entry}" } }</script>`;
  const page = await readFile(join(project, 'index.html'), 'utf8');
  await writeFile(join(project, 'unbundled.html'), page.replace('<head>', `<head>${map}`));
  const unbundled = await answersOf(browser, project, 'unbundled.html');

  for (const [way, text] of Object.entries({ bundled, unbundled })) {
    assert.ok(text.startsWith('{'), `${way}: ${text}`);
    assert.deepEqual(JSON.parse(text), expected, way);
    console.log(`${way}: the answers of ${expected.version} in the browser are those in Node`);
  }
} finally {
  await rm(project, { recursive: true, force: true });
}
