// The plane group of a pattern described with a mirror line along a through the origin: p2mg in
// other axes and with another origin than in its standard setting, the change of coordinates
// between the two, and the Wyckoff positions of points of the pattern.

import { AffineGroup, PlaneGroup, Rational, SymOp } from 'symcrys';

const triplets = ['x,y', 'x,-y', '-x,-y+1/2', '-x,y+1/2'];
const pattern = new AffineGroup(triplets.map((triplet) => SymOp.parse(triplet, { affine: true })));
const found = pattern.spaceGroup();
const setting = found.setting();
const named = setting === undefined ? 'no setting' : `setting ${setting}`;
console.log(`${found.key()}, ${named}, change ${found.changeFromStandard()}`);
const standard = PlaneGroup.of('p2mg').standardSetting();
const operations = pattern.reducedOperations();
found.correspondence().forEach((k, i) => {
  console.log(`  ${operations[i]} from ${standard.operations()[k]}`);
});

const toStandard = found.changeFromStandard().inverse();
for (const x of [
  [new Rational(1, 3), new Rational(0, 1)],
  [new Rational(0, 1), new Rational(1, 4)],
]) {
  const y = toStandard.point(x);
  const position = standard.wyckoffPosition(y);
  console.log(
    `${x.join(',')} is ${y.join(',')} of p2mg: position ` +
      `${position.multiplicity()}${position.letter()} ${position.siteSymmetrySymbol()}`,
  );
}
