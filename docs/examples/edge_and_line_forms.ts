// The edge forms of the plane point group 3m in its two settings, and the forms of the point
// groups of the line, whose faces are points.

import { LineCrystalFormType, LinePointGroup, PlaneCrystalFormType, PlanePointGroup } from 'symcrys';

for (const setting of PlanePointGroup.of('3m').settings()) {
  for (const form of setting.crystalForms()) {
    const kind = form.isBasic() ? 'basic' : 'limiting';
    console.log(
      `${setting}: ${form.multiplicity()}${form.letter()} ${form.faceSymmetrySymbol()}: ` +
        `${PlaneCrystalFormType.format(form.formType())} ${form.millerIndices()} (${kind})`,
    );
  }
}
for (const group of LinePointGroup.ALL) {
  for (const form of group.standardSetting().crystalForms()) {
    console.log(
      `${group}: ${form.multiplicity()}${form.letter()} ${form.faceSymmetrySymbol()}: ` +
        `${LineCrystalFormType.format(form.formType())} ${form.millerIndices()}`,
    );
  }
}
