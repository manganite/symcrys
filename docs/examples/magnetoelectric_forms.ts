// The form of the linear magnetoelectric tensor under each magnetic group of the class -3m: each
// independent component with the components it fixes and their coefficients.

import { MagneticPointGroup, MagneticTensorProperty } from 'symcrys';

const spec = MagneticTensorProperty.spec('Magnetoelectric');
for (const symbol of ["-3m1'", '-3m', "-3m'", "-3'm'", "-3'm"]) {
  const group = MagneticPointGroup.of(symbol);
  const form = group.standardSetting().tensorForm(spec);
  if (form.basis().length === 0) {
    console.log(`${group}: the tensor vanishes`);
    continue;
  }
  console.log(`${group}`);
  form.basis().forEach((row, k) => {
    const name = form.parameters()[k].map((index) => 'xyz'[index]).join('');
    const terms = row.flatMap((x, c) =>
      x === 0 ? [] : [`${'xyz'[Math.floor(c / 3)]}${'xyz'[c % 3]} ${x}`],
    );
    console.log(`  ${name}: ${terms.join(', ')}`);
  });
}
