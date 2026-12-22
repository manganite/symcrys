// The site symmetry of faces of 321: the operations that map each onto itself, its multiplicity,
// and the point group they form, identified with the change from its standard setting.

import { CrystalClass, Hkil } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const text of ['(0001)', '(11-20)', '(10-10)']) {
  const site = setting.siteSymmetry(Hkil.parse(text).toHkl());
  const general = site.isGeneral ? ', general' : '';
  console.log(`${text}: ${site.group.join(' ')}; multiplicity ${site.multiplicity}${general}`);
  const pointGroup = site.pointGroup();
  const standard = pointGroup.setting();
  const named = standard === undefined ? 'no setting' : `setting ${standard}`;
  const change = pointGroup.changeFromStandard();
  console.log(`  point group ${pointGroup.key()}, ${named}; change ${change}`);
}
