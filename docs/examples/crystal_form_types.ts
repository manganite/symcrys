// The types of the crystal forms of 321: their names, their number of faces and their
// eigensymmetry, the symmetry of a form as a polyhedron of its own.

import { CrystalClass, CrystalFormType, Eigensymmetry } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const form of setting.crystalForms()) {
  const formType = form.formType();
  console.log(
    `${CrystalFormType.format(formType)}: ${CrystalFormType.names(formType).join(' or ')}, ` +
      `${CrystalFormType.faces(formType)} faces, ` +
      `eigensymmetry ${Eigensymmetry.format(CrystalFormType.eigensymmetry(formType))}`,
  );
}
