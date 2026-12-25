// The options of every function that takes them, each given as `undefined`, as a caller whose
// types read `exactOptionalPropertyTypes` writes an option it leaves to the default: checked by
// `tsc` under `strict` and again with `exactOptionalPropertyTypes` (`tsconfig.exact.json`), where
// an option declared without `| undefined` would refuse the value.

import {
  AffineGroup,
  CartesianGroup,
  CartesianOp,
  CoordinateChange,
  CrystalClass,
  FriezeGroup,
  LatticeBasis,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  OrthogonalMatrix,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  SymOp,
  Tensor,
  TensorSpec,
} from 'symcrys';

const absent = undefined;
SymOp.parse('x', { affine: absent, magnetic: absent });
SymOp.identity(1, { affine: absent, magnetic: absent });
new SymOp([[1]], absent, { timeReversal: absent });
SymOp.read([[1]], [0], { timeReversal: absent });
new CartesianOp([[1]], { timeReversal: absent });
new CartesianOp([[1]]).describe({ tolerance: absent });
new OrthogonalMatrix([[1]], { tolerance: absent });
const cartesian = new CartesianGroup([new CartesianOp([[1, 0], [0, -1]])], { tolerance: absent });
cartesian.siteSymmetry([1, 0], { tolerance: absent });
cartesian.orbit([1, 0], { tolerance: absent });
CoordinateChange.read([[1]], [0], { tolerance: absent });
new LatticeBasis([[1, 0], [0, 1]]).operationsInBravaisGroup([SymOp.identity(2)], { tolerance: absent });
const affine = new AffineGroup([SymOp.identity(1, { affine: true })]);
affine.siteSymmetry([0.5], { tolerance: absent });
affine.orbit([0.5], { tolerance: absent });
const m = CrystalClass.of('m');
m.settingWith({ symbol: absent, axes: absent, uniqueAxis: absent });
PlanePointGroup.of('m').settingWith({ symbol: absent });
LinePointGroup.of('m').settingWith({ symbol: absent });
PlaneGroup.of('p2').settingWith({ symbol: absent });
FriezeGroup.of('p2').settingWith({ symbol: absent });
const pm = LineGroup.of('pm').settingWith({ symbol: absent });
const setting = m.standardSetting();
setting.siteSymmetry([0.5, 0, 0], { tolerance: absent });
setting.orbit([0.5, 0, 0], { tolerance: absent });
setting.wyckoffPosition([0.5, 0, 0], { tolerance: absent });
setting.wyckoffDistances([0.5, 0, 0], { latticeBasis: absent, tolerance: absent });
pm.wyckoffPosition([new Rational(1, 2)]);
const tensor = new Tensor(new TensorSpec('One', 'Polar', 'General'), [0, 0, 1], {
  dimension: absent,
  tolerance: absent,
});
Tensor.readVoigt(new TensorSpec('Two', 'Polar', 'TotallySymmetric'), [1, 2, 3, 4, 5, 6], ['Two'], {
  tolerance: absent,
});
tensor.spec();
const magnetic = MagneticPointGroup.of("2'").settingWith({ symbol: absent, axes: absent, uniqueAxis: absent });
magnetic.siteSymmetry([0.5, 0, 0], { tolerance: absent });
magnetic.wyckoffPosition([0.5, 0, 0], { tolerance: absent });
magnetic.cartesianWyckoffPosition([0.5, 0, 0], { tolerance: absent });
setting.cartesianWyckoffPosition([0.5, 0, 0], { tolerance: absent });
