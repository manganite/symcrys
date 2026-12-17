// Times calls of the built package (`npm run build` first) in Node, the groups of a caller first:
// `npm run benchmark`. Each case runs in a process of its own, so that "first" is the first call
// after the import, with no result of the crate computed before; "later" is the mean of the
// further calls of the case. The input is that of the cases of the crate (`benches/timings.rs`,
// "Groups of a caller"): the Cartesian operations of m-3m, exact or each entry written to six
// decimals as a caller gives them, and the operations of p6mm. A case compares like with like:
// where symcrys makes the group of a list on its first call, so does the case. The last cases
// repeat small calls of a setting many times, so that "later" is the time with the JIT warm, where
// the conversion of the result at the boundary weighs most beside what the crate computes.
//
//   --case N     runs the case N alone, in this process, and writes its times as JSON;
//   --runs R     runs each case R times, each in a fresh process, and writes the mean and the
//                range of the runs (default 1);
//   --symcrys D  times the same calls of the TypeScript library symcrys built in the directory D
//                (its `packages/ts/dist`) instead of the package, where it has them.
//
// The numbers depend on the machine and the build: compare runs on one machine.

import { spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

/** A Cartesian matrix with each entry written to six decimals. */
const sixDecimals = (rows) => rows.map((row) => row.map((x) => Math.round(x * 1e6) / 1e6));

/** The case's calls in the package (`npm`) and in symcrys (`symcrys`, where it has them): each a
 * setup that returns the call; `n` the number of later calls. */
const CASES = [
  {
    label: 'CartesianGroup + pointGroup, m-3m to six decimals',
    n: 20,
    npm: ({ CartesianGroup, CartesianOp, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m')
        .defaultSetting()
        .cartesianOperations()
        .map((op) => new CartesianOp(sixDecimals(op.matrix())));
      return () => new CartesianGroup(ops).pointGroup();
    },
    symcrys: ({ classes }) => {
      const ops = classes.operations('m-3m').map((op) => ({ cartesian: sixDecimals(op.cartesian), timeReversal: false }));
      return () => classes.pointGroupOf(ops);
    },
  },
  {
    label: 'CartesianGroup, m-3m to six decimals',
    n: 20,
    npm: ({ CartesianGroup, CartesianOp, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m')
        .defaultSetting()
        .cartesianOperations()
        .map((op) => new CartesianOp(sixDecimals(op.matrix())));
      return () => new CartesianGroup(ops);
    },
  },
  {
    label: 'pointGroup of a CartesianGroup held, m-3m',
    n: 20,
    npm: ({ CartesianGroup, CartesianOp, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m')
        .defaultSetting()
        .cartesianOperations()
        .map((op) => new CartesianOp(sixDecimals(op.matrix())));
      const group = new CartesianGroup(ops);
      return () => group.pointGroup();
    },
  },
  {
    // The group is made on the first call and held, as symcrys keeps the group of a list it has
    // seen; every call asks of another direction.
    label: 'siteSymmetry + orbit of m-3m, a new direction each call',
    n: 200,
    npm: ({ CartesianGroup, CartesianOp, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m')
        .defaultSetting()
        .cartesianOperations()
        .map((op) => new CartesianOp(sixDecimals(op.matrix())));
      let group;
      let shift = 0;
      return () => {
        group ??= new CartesianGroup(ops);
        shift += 1;
        group.siteSymmetry([1, 2, 3 + shift]);
        group.orbit([1, 2, 3 + shift]);
      };
    },
    symcrys: ({ classes }) => {
      const ops = classes.operations('m-3m').map((op) => ({ cartesian: sixDecimals(op.cartesian), timeReversal: false }));
      let shift = 0;
      return () => {
        shift += 1;
        classes.siteSymmetryOf(ops, [1, 2, 3 + shift]);
        classes.orbitOf(ops, [1, 2, 3 + shift]);
      };
    },
  },
  {
    // The group of the caller's list is made on the first call and held, as symcrys makes the
    // group of a list on its first call and keeps it; the later calls ask of the same direction.
    label: 'siteSymmetry of m-3m, [110], the group made on the first call',
    n: 200,
    npm: ({ CartesianGroup, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m').defaultSetting().cartesianOperations();
      let group;
      return () => {
        group ??= new CartesianGroup(ops);
        return group.siteSymmetry([1, 1, 0]);
      };
    },
    symcrys: ({ classes }) => {
      const ops = classes.operations('m-3m');
      return () => classes.siteSymmetryOf(ops, [1, 1, 0]);
    },
  },
  {
    label: 'orbit of m-3m, [110], the group made on the first call',
    n: 200,
    npm: ({ CartesianGroup, CrystalClass }) => {
      const ops = CrystalClass.of('m-3m').defaultSetting().cartesianOperations();
      let group;
      return () => {
        group ??= new CartesianGroup(ops);
        return group.orbit([1, 1, 0]);
      };
    },
    symcrys: ({ classes }) => {
      const ops = classes.operations('m-3m');
      return () => classes.orbitOf(ops, [1, 1, 0]);
    },
  },
  {
    label: 'AffineGroup + spaceGroup, p6mm',
    n: 20,
    npm: ({ AffineGroup, PlaneGroup }) => {
      const ops = PlaneGroup.of('p6mm').defaultSetting().operations();
      return () => new AffineGroup(ops).spaceGroup();
    },
    symcrys: ({ plane }) => {
      const ops = plane.operations('p6mm');
      return () => plane.planeGroupOf(ops);
    },
  },
  {
    // The package returns more than symcrys here: the site symmetry of a setting holds the
    // site-symmetry group and the lattice translations of its operations besides their indices.
    label: 'siteSymmetry of a setting, m-3m, [111]',
    n: 200,
    npm: ({ CrystalClass, Uvw }) => () => CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Uvw(1, 1, 1)),
    symcrys: ({ classes }) => () => classes.siteSymmetry('m-3m', { uvw: [1, 1, 1] }),
  },
  {
    // The Cartesian group of a setting, a handle to static data of the crate made before the
    // clock starts: the questions alone.
    label: 'siteSymmetry of the Cartesian group of a setting, m-3m, [110]',
    n: 200,
    npm: ({ CrystalClass }) => {
      const group = CrystalClass.of('m-3m').defaultSetting().cartesianGroup();
      return () => group.siteSymmetry([1, 1, 0]);
    },
  },
  {
    label: 'orbit of the Cartesian group of a setting, m-3m, [110]',
    n: 200,
    npm: ({ CrystalClass }) => {
      const group = CrystalClass.of('m-3m').defaultSetting().cartesianGroup();
      return () => group.orbit([1, 1, 0]);
    },
  },
  // Small calls repeated until the JIT is warm, where the conversion at the boundary weighs most
  // beside what the crate computes.
  {
    label: 'siteSymmetry of a setting, m-3m, [111], JIT warm',
    n: 20000,
    npm: ({ CrystalClass, Uvw }) => () => CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Uvw(1, 1, 1)),
    symcrys: ({ classes }) => () => classes.siteSymmetry('m-3m', { uvw: [1, 1, 1] }),
  },
  {
    label: 'operations of a setting, m-3m, JIT warm',
    n: 5000,
    npm: ({ CrystalClass }) => () => CrystalClass.of('m-3m').defaultSetting().operations(),
    symcrys: ({ classes }) => () => classes.operations('m-3m'),
  },
  {
    label: 'orbit of a setting, m-3m, (123), JIT warm',
    n: 5000,
    npm: ({ CrystalClass, Hkl }) => () => CrystalClass.of('m-3m').defaultSetting().orbit(new Hkl(1, 2, 3)),
  },
  {
    label: 'crystalForms of a setting, m-3m, JIT warm',
    n: 2000,
    npm: ({ CrystalClass }) => () => CrystalClass.of('m-3m').defaultSetting().crystalForms(),
  },
  {
    label: 'wyckoffPositions of a setting, p6mm, JIT warm',
    n: 5000,
    npm: ({ PlaneGroup }) => () => PlaneGroup.of('p6mm').defaultSetting().wyckoffPositions(),
  },
];

/** The value of the option `name`, or `undefined`. */
function option(name) {
  const i = process.argv.indexOf(name);
  return i < 0 ? undefined : process.argv[i + 1];
}

/** The library whose calls are timed: the package, or symcrys built in `directory`. */
async function library(directory) {
  if (directory === undefined) return import('symcrys');
  const dist = pathToFileURL(`${directory.replace(/\/$/, '')}/`);
  return {
    classes: await import(new URL('index.js', dist).href),
    plane: await import(new URL('plane.js', dist).href),
  };
}

/** Times the case `index` in this process: the first call, then the mean of `n` further calls,
 * in milliseconds. */
async function timed(index, directory) {
  const c = CASES[index];
  const setup = directory === undefined ? c.npm : c.symcrys;
  if (setup === undefined) return undefined;
  const call = setup(await library(directory));
  let t = performance.now();
  call();
  const first = performance.now() - t;
  t = performance.now();
  for (let i = 0; i < c.n; i++) call();
  return { first, later: (performance.now() - t) / c.n };
}

/** The mean and the range of times in milliseconds, as text of milliseconds, or of microseconds
 * below 0.1 ms. */
function summary(values) {
  const mean = values.reduce((a, b) => a + b, 0) / values.length;
  const [scale, unit, digits] = mean < 0.1 ? [1000, 'µs', 2] : [1, 'ms', mean < 1 ? 3 : 2];
  const text = (x) => (x * scale).toFixed(digits);
  const range = values.length > 1 ? ` (${text(Math.min(...values))}–${text(Math.max(...values))})` : '';
  return `${text(mean)} ${unit}${range}`;
}

const directory = option('--symcrys');
const index = option('--case');
if (index !== undefined) {
  process.stdout.write(`${JSON.stringify(await timed(Number(index), directory)) ?? 'null'}\n`);
} else {
  const runs = Number(option('--runs') ?? 1);
  const script = fileURLToPath(import.meta.url);
  for (const [i, c] of CASES.entries()) {
    const times = [];
    for (let run = 0; run < runs; run++) {
      const args = [script, '--case', String(i), ...(directory === undefined ? [] : ['--symcrys', directory])];
      const child = spawnSync(process.execPath, args, { encoding: 'utf8' });
      if (child.status !== 0) throw new Error(`case ${i}: ${child.stderr}`);
      const result = JSON.parse(child.stdout);
      if (result !== null) times.push(result);
    }
    const label = `${i} ${c.label}`.padEnd(66);
    if (times.length === 0) {
      console.log(`${label} —`);
    } else {
      const first = summary(times.map((t) => t.first)).padStart(26);
      console.log(`${label} first ${first}   later ${summary(times.map((t) => t.later))}`);
    }
  }
}
