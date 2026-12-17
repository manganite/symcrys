# symcrys

Crystallographic symmetry following the _International Tables for Crystallography_: the crystal
classes and the magnetic point groups, the plane point groups and the plane groups, the frieze
groups, and the point groups and space groups of one dimension, with their settings, operations,
symbols, Wyckoff positions, site symmetry and orbits, crystal forms, changes of coordinates and
the forms of property tensors. The package is the Rust crate
[`symcrys`](https://github.com/manganite/symcrys_rust) compiled to WebAssembly, with an API in
TypeScript; every function is synchronous once the import has resolved.

## Installation

```sh
npm install symcrys
```

The package is an ES module for browsers, bundlers and Node ≥ 22.12, where `require` loads it as
well.

## Example

```ts
import { CrystalClass, Uvw } from 'symcrys';

const m3m = CrystalClass.of('m-3m');
m3m.order(); // => 48
m3m.defaultSetting().siteSymmetry(new Uvw(1, 1, 0)).multiplicity; // => 12
```

## Loading

The entry for browsers, bundlers and CDNs fetches the WebAssembly module next to it, of about
3 MB (1 MB gzipped), and initialises it by a top-level `await`; the entry for Node reads it
synchronously.

**Vite 8 or later** needs no configuration, in development, in the build and under vitest in Node
and jsdom. Vite 6 and 7 need `build.target: 'es2022'` and `optimizeDeps.exclude: ['symcrys']`.

**A progressive web app** whose service worker Workbox generates (`vite-plugin-pwa`) precaches the
`.wasm` file by Workbox's default patterns, whose limit of 2 MiB per file is below the module and
fails the build. Raise it to 4 MiB, the budget of the module, in `vite.config.ts`
(`injectManifest: { maximumFileSizeToCacheInBytes: … }` for the strategy `injectManifest`):

```ts vite.config.ts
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
statically until the module is loaded and initialised, the entry of an application included,
so that its interface waits for the module. An application that shows its interface first imports
the package dynamically, after its first render:

```ts
// After the first render: the package loads while the interface is shown.
const { CrystalClass } = await import('symcrys');
CrystalClass.of('4/mmm').order(); // => 16
```

In React, the components that use the package are loaded lazily, and only they import it:

```tsx src/App.tsx
import { lazy, Suspense } from 'react';

// `./Tensors` imports symcrys; nothing else of the application does.
const Tensors = lazy(() => import('./Tensors'));

export function App() {
  return (
    <main>
      <h1>Tensors</h1>
      <Suspense fallback={<p>Loading…</p>}>
        <Tensors />
      </Suspense>
    </main>
  );
}
```

## Documentation

Every class, function and member has a doc comment with an example in the declarations of the
package, which an editor shows. The mathematics and its print sources are documented in the
rustdoc of the crate, [docs.rs/symcrys](https://docs.rs/symcrys); how its API maps to this package
is [`crates/MAPPING.md`](https://github.com/manganite/symcrys_rust/blob/main/crates/MAPPING.md).

## Licence

MIT
