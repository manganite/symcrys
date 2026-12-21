// The settings of a group in their order, the standard setting first: their numbers, their short
// and full symbols, and the axes or the unique axis that tell them apart.

import { CrystalClass, PlanePointGroup, UniqueAxis } from 'symcrys';

for (const setting of CrystalClass.of('-3m').settings()) {
  const axes = setting.axes();
  if (axes === undefined) throw new Error('a trigonal class has axes');
  // The axes are printed by the name of their member until the axial system has a text form.
  const standard = setting.isStandard() ? ' (standard)' : '';
  console.log(
    `-3m, setting ${setting.number()}${standard}: ${setting.symbol()}, ` +
      `full symbol ${setting.fullSymbol()}, ${axes.toLowerCase()} axes`,
  );
}
for (const setting of CrystalClass.of('2/m').settings()) {
  const axis = setting.uniqueAxis();
  if (axis === undefined) throw new Error('a monoclinic class has a unique axis');
  console.log(
    `2/m, setting ${setting.number()}: ${setting.symbol()}, ` +
      `full symbol ${setting.fullSymbol()}, unique axis ${UniqueAxis.letter(axis)}`,
  );
}
for (const plane of PlanePointGroup.of('3m').settings()) {
  console.log(`plane 3m, setting ${plane.number()}: ${plane.symbol()}`);
}
