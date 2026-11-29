// Checks the npm package as a user installs it (npm run check:package, after npm run build).
//
// Packs packages/ts (or takes the tarball given as the argument), installs it into an empty project
// outside the workspace, and there
//   - checks what the tarball holds: no test-only code, and the sources its source maps name;
//   - runs the checks of scripts/check-package/ in Node, as ES modules and by require;
//   - type-checks a TypeScript file against the installed declarations, with TypeScript 6 and 7,
//     in the module resolutions NodeNext and Bundler, with the declarations themselves checked;
//   - bundles the same checks for the browser with esbuild and loads the page in headless Chrome,
//     and loads dist/ unbundled in a page by an import map, as the applications load it (the
//     browser named by CHROME, or the first of google-chrome, chromium found on the PATH).

import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { basename, delimiter, dirname, extname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const repository = fileURLToPath(new URL('..', import.meta.url));
const checks = join(repository, 'scripts', 'check-package');
const dist = join(repository, 'packages', 'ts', 'dist');
/** @type {string[]} */
const errors = [];

/** @param {string} command @param {string[]} args @param {string} cwd */
const run = (command, args, cwd) => execFileSync(command, args, { cwd, encoding: 'utf8', stdio: 'pipe' });

/** @param {string} step @param {() => void} body */
function step(step, body) {
  try {
    body();
    console.log(`ok   ${step}`);
  } catch (error) {
    const e = /** @type {{ stdout?: string, stderr?: string, message?: string }} */ (error);
    errors.push(`${step}:\n${[e.stdout, e.stderr].filter(Boolean).join('\n').trim() || e.message}`);
    console.log(`FAIL ${step}`);
  }
}

/** @param {string} dir @returns {string[]} */
function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name)],
  );
}

if (!process.argv[2] && !existsSync(dist)) {
  console.error('packages/ts/dist/ is missing; run npm run build first.');
  process.exit(1);
}

const project = mkdtempSync(join(tmpdir(), 'symcrys-package-'));
try {
  // The tarball: the one given, or packed from the dist/ of this checkout without rebuilding it.
  let tarball = process.argv[2] ? resolve(process.argv[2]) : '';
  if (!tarball) {
    const packed = JSON.parse(
      run('npm', ['pack', '--json', '--ignore-scripts', '-w', 'symcrys', '--pack-destination', project], repository),
    );
    tarball = join(project, packed[0].filename);
  }
  console.log(`package ${basename(tarball)} in ${project}`);

  writeFileSync(
    join(project, 'package.json'),
    JSON.stringify({ name: 'symcrys-package-check', version: '0.0.0', private: true, type: 'module' }, null, 2),
  );
  run('npm', ['install', '--no-audit', '--no-fund', '--no-package-lock', tarball], project);
  for (const file of ['checks.js', 'node.mjs', 'require.cjs', 'browser.js', 'types.ts']) {
    copyFileSync(join(checks, file), join(project, file));
  }
  const installed = join(project, 'node_modules', 'symcrys');

  step('the tarball holds no test-only code, and the files its source maps name', () => {
    /** @type {string[]} */
    const found = [];
    for (const file of files(installed)) {
      const name = relative(installed, file).split(sep).join('/');
      if (/\.test\.|\.fixtures\.json$|\.pins\.json$|(^|\/)testUtils\//.test(name)) found.push(`test-only ${name}`);
      const mapping = /\/\/# sourceMappingURL=(\S+)\s*$/.exec(name.endsWith('.js') ? readFileSync(file, 'utf8') : '');
      if (mapping !== null && !existsSync(join(dirname(file), mapping[1]))) {
        found.push(`${name} names ${mapping[1]}, which is not in the tarball`);
      }
      if (name.endsWith('.map')) {
        const map = JSON.parse(readFileSync(file, 'utf8'));
        for (const source of map.sources) {
          const path = join(dirname(file), map.sourceRoot ?? '', source);
          if (!existsSync(path)) found.push(`${name} names ${source}, which is not in the tarball`);
        }
      }
    }
    if (found.length > 0) throw new Error(found.join('\n'));
  });

  step('Node: the three entry points as ES modules', () => run(process.execPath, ['node.mjs'], project));
  step('Node: the three entry points by require', () => run(process.execPath, ['require.cjs'], project));

  for (const [compiler, tsc] of [
    ['TypeScript 6', join(repository, 'node_modules', 'typescript', 'bin', 'tsc')],
    ['TypeScript 7', join(repository, 'node_modules', 'typescript7', 'bin', 'tsc')],
  ]) {
    for (const [resolution, module] of [
      ['NodeNext', 'NodeNext'],
      ['Bundler', 'ESNext'],
    ]) {
      const config = `tsconfig.${resolution.toLowerCase()}.json`;
      writeFileSync(
        join(project, config),
        JSON.stringify({
          compilerOptions: {
            target: 'ES2022',
            lib: ['ES2022'],
            types: [],
            module,
            moduleResolution: resolution,
            strict: true,
            noEmit: true,
            skipLibCheck: false,
            verbatimModuleSyntax: true,
          },
          files: ['types.ts'],
        }),
      );
      step(`${compiler}, ${resolution}: the declarations of the three entry points`, () =>
        run(process.execPath, [tsc, '-p', config], project),
      );
    }
  }

  const bundle = await build({
    entryPoints: [join(project, 'browser.js')],
    absWorkingDir: project,
    bundle: true,
    platform: 'browser',
    format: 'esm',
    target: 'es2022',
    write: false,
    logLevel: 'silent',
  }).then(
    (result) => result.outputFiles[0].text,
    (/** @type {Error} */ error) => {
      errors.push(`esbuild for the browser:\n${error.message}`);
      return undefined;
    },
  );
  console.log(`${bundle === undefined ? 'FAIL' : 'ok  '} esbuild: the three entry points bundled for the browser`);

  const browser = findBrowser();
  if (browser === undefined) {
    errors.push('no browser: set CHROME to the path of Chrome or Chromium');
  } else {
    const site = await serve(project, bundle ?? '');
    try {
      for (const [what, path] of [
        ...(bundle === undefined ? [] : [['Chrome: the bundle in a page', '/bundled.html']]),
        ['Chrome: dist/ unbundled, by an import map', '/unbundled.html'],
      ]) {
        const outcome = await resultInBrowser(browser, `${site.url}${path}`);
        if (outcome === '{"failures":[]}') console.log(`ok   ${what}`);
        else {
          errors.push(`${what}:\n${outcome}`);
          console.log(`FAIL ${what}`);
        }
      }
    } finally {
      site.close();
    }
  }
} finally {
  rmSync(project, { recursive: true, force: true });
}

if (errors.length > 0) {
  console.error(`\ncheck:package failed:\n\n${errors.join('\n\n')}`);
  process.exit(1);
}
console.log('check:package ok');

/** @returns {string | undefined} */
function findBrowser() {
  if (process.env.CHROME) return process.env.CHROME;
  for (const name of ['google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser']) {
    for (const dir of (process.env.PATH ?? '').split(delimiter)) {
      if (dir && existsSync(join(dir, name))) return join(dir, name);
    }
  }
  return undefined;
}

/**
 * A page that runs browser.js and shows its result in #result; an error while a module loads (a
 * module not found, an exception at load) is shown there too.
 * @param {string} head what loads browser.js
 * @returns {string}
 */
function page(head) {
  return (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>symcrys</title><script>' +
    "addEventListener('error', (e) => { document.getElementById('result').textContent = JSON.stringify({ " +
    "failures: [`while loading: ${e.error?.stack ?? e.message ?? e.target?.src ?? 'an error'}`] }); }, true);" +
    `</script>${head}</head><body><pre id="result">not run</pre></body></html>`
  );
}

/**
 * Serves, on 127.0.0.1, the page with the bundle (/bundled.html), the page that loads dist/ of the
 * installed package unbundled by an import map, as the applications load it (/unbundled.html), and
 * the files of the project for the latter.
 * @param {string} project @param {string} bundle
 * @returns {Promise<{ url: string, close: () => void }>}
 */
async function serve(project, bundle) {
  const dist = '/node_modules/symcrys/dist';
  const imports = {
    symcrys: `${dist}/index.js`,
    'symcrys/magnetic': `${dist}/magnetic.js`,
    'symcrys/plane': `${dist}/plane.js`,
    'symcrys/package.json': '/node_modules/symcrys/package.json',
  };
  /** @type {Record<string, string>} */
  const pages = {
    '/bundled.html': page('<script type="module" src="/bundle.js"></script>'),
    '/unbundled.html': page(
      `<script type="importmap">${JSON.stringify({ imports })}</script><script type="module" src="/browser.js"></script>`,
    ),
  };
  /** @type {Record<string, string>} */
  const types = { '.js': 'text/javascript', '.json': 'application/json', '.html': 'text/html' };
  const server = createServer((request, response) => {
    const path = new URL(request.url ?? '/', 'http://127.0.0.1').pathname;
    const file = resolve(project, `.${decodeURIComponent(path)}`);
    if (path in pages) response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(pages[path]);
    else if (path === '/bundle.js') response.writeHead(200, { 'content-type': 'text/javascript' }).end(bundle);
    else if (file.startsWith(project + sep) && existsSync(file) && extname(file) in types)
      response.writeHead(200, { 'content-type': `${types[extname(file)]}; charset=utf-8` }).end(readFileSync(file));
    else response.writeHead(404).end();
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', () => done(undefined)));
  const address = server.address();
  const port = typeof address === 'object' && address !== null ? address.port : 0;
  return { url: `http://127.0.0.1:${port}`, close: () => server.close() };
}

/**
 * The text of #result once `url` has loaded in headless `browser`, or what went wrong. The browser
 * runs in a process group of its own, killed as a whole after two minutes.
 * @param {string} browser @param {string} url
 * @returns {Promise<string>}
 */
async function resultInBrowser(browser, url) {
  const { code, stdout, stderr } = await new Promise((done) => {
    const child = spawn(
      browser,
      [
        '--headless',
        '--no-sandbox',
        '--disable-gpu',
        '--no-first-run',
        '--no-default-browser-check',
        '--virtual-time-budget=30000',
        '--dump-dom',
        url,
      ],
      { detached: process.platform !== 'win32' },
    );
    let out = '';
    let err = '';
    child.stdout.on('data', (chunk) => (out += chunk));
    child.stderr.on('data', (chunk) => (err += chunk));
    const timer = setTimeout(() => {
      err += '\nkilled after 120 s';
      try {
        if (child.pid !== undefined && process.platform !== 'win32') process.kill(-child.pid, 'SIGKILL');
        else child.kill('SIGKILL');
      } catch {
        child.kill('SIGKILL');
      }
    }, 120000);
    child.on('error', (error) => {
      clearTimeout(timer);
      done({ code: -1, stdout: out, stderr: `${err}\n${error.message}` });
    });
    child.on('close', (code) => {
      clearTimeout(timer);
      done({ code, stdout: out, stderr: err });
    });
  });
  const match = /<pre id="result">([\s\S]*?)<\/pre>/.exec(stdout);
  if (match === null) return `${browser} exited with ${code} and printed no #result\n${stderr}`.trim();
  return match[1]
    .replaceAll('&lt;', '<')
    .replaceAll('&gt;', '>')
    .replaceAll('&quot;', '"')
    .replaceAll('&#39;', "'")
    .replaceAll('&amp;', '&');
}
