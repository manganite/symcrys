# Getting started

## Installation

The crate and the two packages are not yet published on crates.io, PyPI and npm. Until their first
release, Cargo takes the crate from the repository, and each package is built from a clone of the
repository; both need Rust 1.88 or later. What else a build needs is listed in the section
"Development" of the
[README of the repository](https://github.com/manganite/symcrys_rust#development). The packages
named `symcrys` that PyPI and npm hold, up to version 0.17, are the predecessor of these and have a
different API.

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

In `Cargo.toml`:

```toml
[dependencies]
symcrys = { git = "https://github.com/manganite/symcrys_rust" }
```
````

````{tab-item} Python
:sync: python

The package needs Python 3.10 or later and NumPy 2.2.6 or later, which pip installs with it. In the
clone:

```bash
python -m pip install ./crates/symcrys-py
```
````

````{tab-item} TypeScript
:sync: typescript

The package is an ES module for browsers, bundlers and Node 22.12 or later. In
`crates/symcrys-wasm` of the clone, `npm ci` and `npm run build` build it and `npm pack` packs it;
the project that uses it installs the archive:

```bash
npm install <clone>/crates/symcrys-wasm/symcrys-<version>.tgz
```

How a web application loads it: [below](#the-npm-package-in-a-web-application).
````
`````

## A first example

A crystal class is a [key of its family](families.md#keys), read from its Hermann–Mauguin symbol.
Its standard [setting](settings.md) answers the questions asked of the group in a basis: here the
[site symmetry](point-groups.md#site-symmetry) of the direction [110], whose orbit, the directions
⟨110⟩, has 12 members.

```{example} getting_started
```

## The npm package in a web application

The entry for browsers, bundlers and CDNs fetches the WebAssembly module next to it, of about
3 MB (1 MB gzipped), and initialises it by a top-level `await`, so that every function is
synchronous once the import has resolved; the entry for Node reads it synchronously.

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
the package dynamically, in a function it calls once the interface has rendered:

```ts
// Called after the first render; the package loads while the interface is shown.
async function order(symbol: string): Promise<number> {
  const { CrystalClass } = await import('symcrys');
  return CrystalClass.of(symbol).order();
}

await order('4/mmm'); // => 16
```

In React, the components that use the package are loaded by `lazy`, and only they import it.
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

// `./Order` imports symcrys; nothing else of the application does.
const Order = lazy(() => import('./Order'));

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
