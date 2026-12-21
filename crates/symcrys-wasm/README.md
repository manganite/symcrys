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
m3m.standardSetting().siteSymmetry(new Uvw(1, 1, 0)).multiplicity; // => 12
```

## Loading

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

```tsx src/Order.tsx
import { CrystalClass } from 'symcrys';

export default function Order() {
  return <p>4/mmm: {CrystalClass.of('4/mmm').order()} operations</p>;
}
```

```tsx src/App.tsx
import { lazy, Suspense } from 'react';

// `./Order` imports symcrys; nothing else of the application does.
const Order = lazy(() => import('./Order'));

export function App() {
  return (
    <main>
      <h1>Crystal classes</h1>
      <Suspense fallback={<p>Loading…</p>}>
        <Order />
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
