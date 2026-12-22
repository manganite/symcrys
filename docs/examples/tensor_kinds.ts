// The kind of the tensor of each named property and that of the elastic stiffnesses: rank, polar
// or axial, time parity, intrinsic symmetry, and the independent components that this symmetry
// alone leaves, those under the group 1.

import {
  IntrinsicSymmetry,
  MagneticPointGroup,
  MagneticTensorProperty,
  MagneticTensorSpec,
  TensorKind,
  TensorRank,
  TensorSpec,
  TimeParity,
} from 'symcrys';

const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
const kinds: [string, MagneticTensorSpec][] = MagneticTensorProperty.ALL.map((property) => [
  MagneticTensorProperty.format(property),
  MagneticTensorProperty.spec(property),
]);
kinds.push(['elastic stiffnesses', MagneticTensorSpec.from(elastic)]);
const group = MagneticPointGroup.of('1').standardSetting();
for (const [name, magnetic] of kinds) {
  const spec = magnetic.spec();
  const count = group.tensorForm(magnetic).parameters().length;
  console.log(
    `${name}: rank ${TensorRank.number(spec.rank())}, ${TensorKind.format(spec.kind())}, ` +
      `${TimeParity.format(magnetic.timeParity())}, ` +
      `${IntrinsicSymmetry.format(spec.intrinsicSymmetry())}; ${count} components`,
  );
}
