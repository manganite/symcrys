// The symbol 31m read as a crystal class, which has no orientation, and as a setting, which has:
// the setting each gives, and the independent components of the piezoelectric tensor in it.

import { CrystalClass, Setting, TensorProperty } from 'symcrys';

/** The independent components of the piezoelectric tensor by the letters of their indices. */
function components(setting: Setting<CrystalClass>): string {
  const form = setting.tensorForm(TensorProperty.spec('Piezoelectric'));
  return form.parameters().map((p) => p.map((index) => 'xyz'[index]).join('')).join(' ');
}

const crystalClass = CrystalClass.of('31m');
const standard = crystalClass.standardSetting();
console.log(`as a class: ${crystalClass}, standard setting ${standard}`);
console.log(`  ${components(standard)}`);
const setting = Setting.parse(CrystalClass, '31m');
console.log(`as a setting: ${setting}`);
console.log(`  ${components(setting)}`);
