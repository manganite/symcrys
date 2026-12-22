// The site symmetry of faces of 321: the operations that map each onto itself, its multiplicity,
// and the point group they form, identified with the basis of its standard setting.

import { CrystalClass, Hkil } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const text of ['(0001)', '(11-20)', '(10-10)']) {
  const site = setting.siteSymmetry(Hkil.parse(text).toHkl());
  const general = site.isGeneral ? ', general' : '';
  console.log(`${text}: ${site.group.join(' ')}; multiplicity ${site.multiplicity}${general}`);
  const pointGroup = site.pointGroup();
  const standard = pointGroup.setting();
  const named = standard === undefined ? 'no setting' : `setting ${standard}`;
  const basis = pointGroup.changeFromStandard().inverseLinearPart();
  const [a, b, c] = [0, 1, 2].map((j) => basis.map((row) => row[j]).join(' '));
  console.log(`  point group ${pointGroup.key()}, ${named}; a = ${a}, b = ${b}, c = ${c}`);
}
