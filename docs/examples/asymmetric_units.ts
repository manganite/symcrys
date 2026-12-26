// The asymmetric units of two plane groups and of a frieze group: the conditions of each with
// their inequalities (m,n)·(x,y) ≤ c, and the vertices and unbounded directions of the region.

import { AsymmetricUnit, FriezeGroup, PlaneGroup } from 'symcrys';

/** The conditions with their inequalities, the vertices and, for an unbounded unit, the directions. */
function show(unit: AsymmetricUnit): void {
  for (const condition of unit.conditions()) {
    const inequalities = condition.inequalities().map((inequality) => {
      const [a, b] = inequality.coefficients;
      return `(${a},${b})·(x,y) ≤ ${inequality.bound}`;
    });
    console.log(`  ${condition}: ${inequalities.join(', ')}`);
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
