// A crystal class read from its symbol, its order, and a site symmetry in its standard setting.

import { CrystalClass, Uvw } from 'symcrys';

const crystalClass = CrystalClass.of('m-3m');
console.log(`${crystalClass}: order ${crystalClass.order()}`);
const setting = crystalClass.standardSetting();
const site = setting.siteSymmetry(new Uvw(1, 1, 0));
console.log(`multiplicity of [110]: ${site.multiplicity}`);
