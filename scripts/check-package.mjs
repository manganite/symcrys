// Checks the npm package as a user installs it (npm run check:package, after npm run build).
//
// Packs packages/ts (or takes the tarball given as the argument), installs it into an empty project
// outside the workspace, and there
//   - checks what the tarball holds: no test-only code, and the sources its source maps name;
//   - runs the checks of scripts/check-package/ in Node, as ES modules and by require;
//   - type-checks a TypeScript file against the installed declarations, with TypeScript 6 and 7,
//     in the module resolutions NodeNext and Bundler, with the declarations themselves checked;
//   - bundles the same checks for the browser with esbuild and loads the page in headless Chrome
//     (the browser named by CHROME, or the first of google-chrome, chromium found on the PATH).

import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { basename, delimiter, dirname, join, relative, resolve, sep } from 'node:path';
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

  step('the tarball holds no test-only code, and the sources of its source maps', () => {
    /** @type {string[]} */
    const found = [];
    for (const file of files(installed)) {
      const name = relative(installed, file).split(sep).join('/');
      if (/\.test\.ts$|\.fixtures\.json$|\.pins\.json$|(^|\/)testUtils\//.test(name)) found.push(`test-only ${name}`);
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
  if (bundle !== undefined) {
    const browser = findBrowser();
    if (browser === undefined) {
      errors.push('no browser: set CHROME to the path of Chrome or Chromium');
    } else {
      const outcome = await inBrowser(browser, bundle, project);
      if (outcome === '{"failures":[]}') console.log('ok   Chrome: the bundle in a page');
      else {
        errors.push(`Chrome: the bundle in a page:\n${outcome}`);
        console.log('FAIL Chrome: the bundle in a page');
      }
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
 * The text of #result once the page with the bundle has loaded in headless `browser`, or what went
 * wrong. The page is served from 127.0.0.1, so that the module script loads as on a web server.
 * @param {string} browser @param {string} bundle @param {string} project
 * @returns {Promise<string>}
 */
async function inBrowser(browser, bundle, project) {
  const page =
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>symcrys</title>' +
    '<script type="module" src="./bundle.js"></script></head><body><pre id="result">not run</pre></body></html>';
  const server = createServer((request, response) => {
    if (request.url === '/') response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(page);
    else if (request.url === '/bundle.js')
      response.writeHead(200, { 'content-type': 'text/javascript; charset=utf-8' }).end(bundle);
    else response.writeHead(404).end();
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', () => done(undefined)));
  const address = server.address();
  const port = typeof address === 'object' && address !== null ? address.port : 0;
  try {
    const { code, stdout, stderr } = await new Promise((done) => {
      const child = spawn(browser, [
        '--headless',
        '--no-sandbox',
        '--disable-gpu',
        '--no-first-run',
        '--no-default-browser-check',
        `--user-data-dir=${join(project, 'chrome')}`,
        '--virtual-time-budget=30000',
        '--dump-dom',
        `http://127.0.0.1:${port}/`,
      ]);
      let out = '';
      let err = '';
      child.stdout.on('data', (chunk) => (out += chunk));
      child.stderr.on('data', (chunk) => (err += chunk));
      const timer = setTimeout(() => child.kill(), 120000);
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
  } finally {
    server.close();
  }
}
