// The settings of three black-and-white point groups: symbol, full symbol, and the change from
// the standard setting.

import { MagneticPointGroup } from 'symcrys';

for (const symbol of ["2'm'm", "4'/mmm'", "-3'm'"]) {
  const group = MagneticPointGroup.of(symbol);
  console.log(`${group}`);
  for (const setting of group.settings()) {
    console.log(
      `  ${setting.number()}: ${setting.symbol()}, ${setting.fullSymbol()}; ` +
        `change ${setting.changeFromStandard()}`,
    );
  }
}
