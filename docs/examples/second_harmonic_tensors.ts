// The tensors of second-harmonic generation of chromium oxide above and below its Néel
// temperature: the independent components of the polar time-even and time-odd susceptibility and
// of the axial time-even one, and of the polar one under the unitary subgroup.

import {
  MagneticPointGroup,
  MagneticTensorSpec,
  TensorKind,
  TensorSpec,
  TimeParity,
} from 'symcrys';

const kinds: [TensorKind, TimeParity][] = [
  ['Polar', 'Even'],
  ['Polar', 'Odd'],
  ['Axial', 'Even'],
];
for (const symbol of ["-3m1'", "-3'm'"]) {
  const group = MagneticPointGroup.of(symbol);
  console.log(`${group}`);
  for (const [kind, parity] of kinds) {
    const spec = new TensorSpec('Three', kind, 'SymmetricLastPair');
    const form = group.standardSetting().tensorForm(new MagneticTensorSpec(spec, parity));
    const names = form.parameters().map((p) => p.map((index) => 'xyz'[index]).join(''));
    const components = names.join(' ') || 'vanishes';
    console.log(`  ${TensorKind.format(kind)}, ${TimeParity.format(parity)}: ${components}`);
  }
  const subgroup = group.standardSetting().unitarySubgroup().setting();
  if (subgroup === undefined) throw new Error('the unitary subgroup has a setting');
  const form = subgroup.tensorForm(new TensorSpec('Three', 'Polar', 'SymmetricLastPair'));
  const names = form.parameters().map((p) => p.map((index) => 'xyz'[index]).join(''));
  const components = names.join(' ') || 'vanishes';
  console.log(`  polar, unitary subgroup ${subgroup.key()}: ${components}`);
}
