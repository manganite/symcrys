// A point in floating point under a plane group: within the default tolerance it lies in the
// general position; within a wider one it is set onto the special position it lies near, and its
// site symmetry, Wyckoff position and orbit are those of the point there.

import { PlaneGroup } from 'symcrys';

/** The coordinates of a point to four decimals, separated by commas. */
function point(x: readonly number[]): string {
  return x.map((c) => c.toFixed(4)).join(',');
}

const p4gm = PlaneGroup.of('p4gm').standardSetting();
const x = [0.2501, 0.7499];
let site = p4gm.siteSymmetry(x);
let position = p4gm.wyckoffPosition(x);
console.log(
  `default tolerance: ${point(site.site)}, multiplicity ${site.multiplicity}, ` +
    `position ${position.letter()}`,
);
site = p4gm.siteSymmetry(x, { tolerance: 1e-3 });
position = p4gm.wyckoffPosition(x, { tolerance: 1e-3 });
console.log(
  `tolerance 1e-3: ${point(site.site)}, multiplicity ${site.multiplicity}, ` +
    `position ${position.letter()}`,
);
const orbit = p4gm.orbit(x, { tolerance: 1e-3 }).map((entry) => point(entry.image));
console.log(`  orbit ${orbit.join('; ')}`);
