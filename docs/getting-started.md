# Getting started

## Installation

The crate is on [crates.io](https://crates.io/crates/symcrys), the packages on
[PyPI](https://pypi.org/project/symcrys/) and [npm](https://www.npmjs.com/package/symcrys). The
versions of the packages up to 0.17 are another library with a different API
([documentation](https://manganite.github.io/symcrys-ts/)).

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The crate needs Rust 1.88 or later:

```bash
cargo add symcrys
```
````

````{tab-item} Python
:sync: python

The package needs Python 3.10 or later and NumPy 2.2.6 or later, which pip installs with it:

```bash
python -m pip install symcrys
```
````

````{tab-item} TypeScript
:sync: typescript

The package is an ES module for browsers, bundlers and Node 22.12 or later:

```bash
npm install symcrys
```

The browsers it runs in and how a web application loads it:
[below](#the-npm-package-in-a-web-application).
````
`````

## About this guide

The guide is written once for the three languages: each example shows the same program in Rust,
Python and TypeScript, in tabs, with what it printed when this site was built. The
[reference](reference/index.md) of each language is made by the tool of that language.

symcrys follows the standards of the literature. For the groups with their symbols, settings and
tables that is the _International Tables for Crystallography_ (ITC): Volume A (ITA) in its 6th
edition (2016), with the space-group tables of the 5th (2006); Volume E (2010) for the frieze
groups; and Volume D (2013) for the magnetic point groups and the property tensors. The groups of
one dimension, for which ITC refers to other tables, follow D. B. Litvin, _Magnetic Space Groups_
(2007). Magnetic groups with translations are not in the catalogue; where the guide takes one as an
example, it is given by its operations. The page [Conventions](conventions.md) states each
convention with its printed source, and says where the literature gives no rule and the rule is one
of symcrys. The chapters explain in their own words what symcrys computes; those that rest on the
literature name it at their end, under "Sources".

## A first example

A crystal class is a [key of its family](families.md#keys), read from its Hermann–Mauguin symbol.
Its standard [setting](settings.md) answers the questions asked of the group in a basis: here the
[site symmetry](point-groups.md#site-symmetry) of the direction [110], whose orbit, the directions
⟨110⟩, has 12 members.

```{example} getting_started
```

## The npm package in a web application

The entry for browsers, bundlers and CDNs fetches the WebAssembly module next to it, of about
3.4 MB (1.1 MB gzipped), and initialises it by a top-level `await`, so that every function is
synchronous once the import has resolved; the entry for Node reads it synchronously.

**Browsers.** Chrome and Edge from version 96, Firefox from 93 and Safari from 16.4, on iPhone and
iPad as well, have the features of JavaScript and WebAssembly that the package uses. Before
version 27, Safari has a fault with a top-level `await` ([WebKit bug
242740](https://bugs.webkit.org/show_bug.cgi?id=242740)): an `import()` of the package that begins
while another is still loading it resolves too early, and its first call fails. An application that
imports the package dynamically therefore does so once, as below; static imports from one entry are
not affected.

**Without a bundler**, an application serves copies of the directories `dist` and `pkg` of the
package, side by side, and imports `dist/index.js` by its path; `.wasm` files are served as
`application/wasm`. The same import works in Node, so that tests and tools of the application need no
other, where the nearest `package.json` has `"type": "module"`, as that of the package, which can be
copied beside the two directories.

**Vite 8 or later** needs no configuration, in development, in the build and under vitest in Node
and jsdom. Vite 7 needs `optimizeDeps.exclude: ['symcrys']`, so that the development server finds
the `.wasm` file next to the module; Vite 6 needs `build.target: 'es2022'` as well, for the
top-level `await`.

**A progressive web app.** Workbox precaches the files of the build by its default patterns
(`**/*.{js,wasm,css,html}`), each up to 2 MiB, and leaves a larger file out of the precache with a
warning: the module is larger. `vite-plugin-pwa` makes that warning a failure of the build (its
option `showMaximumFileSizeToCacheInBytesWarning`, false by default, keeps it a warning); other
integrations of Workbox leave the module out silently, and the application then fails offline.
Raise the limit to 4 MiB, the budget of the module, which holds for every version of the package
(with the strategy `injectManifest`, as `injectManifest: { maximumFileSizeToCacheInBytes: … }`):

```{code-block} ts
:caption: vite.config.ts

import { defineConfig } from 'vite';
import { VitePWA } from 'vite-plugin-pwa';

export default defineConfig({
  plugins: [
    VitePWA({
      workbox: { maximumFileSizeToCacheInBytes: 4 * 1024 * 1024 },
    }),
  ],
});
```

**The first render.** The top-level `await` holds every module that imports the package
statically until the module is loaded and initialised, the entry of an application included, so
that its interface waits for the module. An application that shows its interface first imports
the package dynamically once the interface has rendered, by one function that keeps the import for
every later call:

```ts
let symcrys: Promise<typeof import('symcrys')> | undefined;

// The one import of the package in the application.
function load(): Promise<typeof import('symcrys')> {
  symcrys ??= import('symcrys');
  return symcrys;
}

// Called after the first render; the package loads while the interface is shown.
async function order(symbol: string): Promise<number> {
  const { CrystalClass } = await load();
  return CrystalClass.of(symbol).order();
}

await order('4/mmm'); // => 16
```

In React, the components that use the package are loaded by `lazy`, and only they import it. Each is
loaded after the same function `load`, so that several of them, or one of them and a call as above,
can load at the same time:

```{code-block} ts
:caption: src/load.ts

let symcrys: Promise<typeof import('symcrys')> | undefined;

export function load(): Promise<typeof import('symcrys')> {
  symcrys ??= import('symcrys');
  return symcrys;
}
```

`lazy` takes a module whose default export is the component:

```{code-block} tsx
:caption: src/Order.tsx

import { CrystalClass } from 'symcrys';

export default function Order() {
  return <p>4/mmm: {CrystalClass.of('4/mmm').order()} operations</p>;
}
```

```{code-block} tsx
:caption: src/App.tsx

import { lazy, Suspense } from 'react';
import { load } from './load';

// `./Order` imports symcrys by its name: it is loaded once the package is there.
const Order = lazy(() => load().then(() => import('./Order')));

export function App() {
  return (
    <main>
      <h1>Crystal classes</h1>
      <Suspense fallback={<p>Loading</p>}>
        <Order />
      </Suspense>
    </main>
  );
}
```
