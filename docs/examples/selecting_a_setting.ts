// A setting selected by its number, by its symbol, by its axes or unique axis, or as the standard
// setting.

import { CrystalClass, PlanePointGroup } from 'symcrys';

const d3 = CrystalClass.of('32');
console.log(`standard setting: ${d3.standardSetting()}`);
console.log(`setting 2: ${d3.setting(2)}`);
console.log(`symbol 312: ${d3.settingWith({ symbol: '312' })}`);
console.log(`rhombohedral axes: ${d3.settingWith({ axes: 'Rhombohedral' })}`);
// A symbol that several settings share names the standard setting.
console.log(`symbol 32: ${d3.settingWith({ symbol: '32' })}`);
console.log(`symbol 32, rhombohedral axes: ${d3.settingWith({ symbol: '32', axes: 'Rhombohedral' })}`);
console.log(`2/m, unique axis c: ${CrystalClass.of('2/m').settingWith({ uniqueAxis: 'C' })}`);
console.log(`plane 3m, symbol 31m: ${PlanePointGroup.of('3m').settingWith({ symbol: '31m' })}`);
