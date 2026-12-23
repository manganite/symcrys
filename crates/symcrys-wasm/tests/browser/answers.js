// Answers of the package as text: run in a browser and in Node by `scripts/test-browser.mjs`,
// which compares the two.

import * as symcrys from 'symcrys';

/** Keys, integers, fractions, floating-point numbers and an error, each through the module. */
export function answers() {
  const { CoordinateChange, CrystalClass, PlaneGroup, SymcrysError, version } = symcrys;
  const setting = CrystalClass.of('4/mmm').standardSetting();
  let error;
  try {
    CrystalClass.of('7');
  } catch (e) {
    error = [e instanceof SymcrysError, e.kind, e.message];
  }
  return JSON.stringify({
    version: version(),
    exports: Object.keys(symcrys).sort(),
    operations: setting.operations().map(String),
    matrices: setting.cartesianOperations().map((operation) => operation.matrix()),
    positions: PlaneGroup.of('p4gm')
      .standardSetting()
      .wyckoffPositions()
      .map((position) => position.siteSymmetrySymbol()),
    change: String(CoordinateChange.parse('a-b,a+b,2c;0,0,1/2').inverse()),
    error,
  });
}
