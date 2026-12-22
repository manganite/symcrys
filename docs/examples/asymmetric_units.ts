// The asymmetric units of two plane groups and of a frieze group: the inequalities
// (a,b)·(x,y) ≤ c that bound each, and the vertices and unbounded directions of the region.

import { AsymmetricUnit, FriezeGroup, PlaneGroup } from 'symcrys';

/** The inequalities, the vertices and, for an unbounded unit, the directions. */
function show(unit: AsymmetricUnit): void {
  for (const inequality of unit.inequalities()) {
    const [a, b] = inequality.coefficients;
    console.log(`  (${a},${b})·(x,y) <= ${inequality.bound}`);
  }
  const vertices = unit.vertices().map((v) => v.join(','));
  console.log(`  vertices ${vertices.join('; ')}`);
  if (unit.directions().length > 0) {
    const directions = unit.directions().map((d) => d.join(','));
    console.log(`  directions ${directions.join('; ')}`);
  }
}

for (const symbol of ['p4gm', 'p6mm']) {
  const setting = PlaneGroup.of(symbol).standardSetting();
  console.log(`${setting}:`);
  show(setting.asymmetricUnit());
}
const p11m = FriezeGroup.of('p11m').standardSetting();
console.log(`frieze group ${p11m}:`);
show(p11m.asymmetricUnit());
