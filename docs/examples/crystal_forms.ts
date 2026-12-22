// The crystal forms of 321 by Wyckoff position: multiplicity and letter, oriented face symmetry,
// type and the Miller indices of the first face, the basic form of each position first.

import { CrystalClass, CrystalFormType } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const form of setting.crystalForms()) {
  const kind = form.isBasic() ? 'basic' : 'limiting';
  console.log(
    `${form.multiplicity()}${form.letter()} ${form.faceSymmetrySymbol()}: ` +
      `${CrystalFormType.format(form.formType())} ${form.millerIndices()} (${kind})`,
  );
}
