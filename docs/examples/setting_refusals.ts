// What selects no setting: a number the group does not have, a choice that does not apply to it,
// and a symbol of none of its settings.

import { CrystalClass, SymcrysError } from 'symcrys';

try {
  CrystalClass.of('2/m').setting(4);
  throw new Error('2/m has no setting 4');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'UnknownSetting') {
    console.log(`no setting ${error.data.number}: the group has ${error.data.count}`);
  } else {
    throw error;
  }
}
try {
  CrystalClass.of('m-3m').settingWith({ axes: 'Hexagonal' });
  throw new Error('m-3m has no choice of axes');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'InvalidInput') {
    console.log(`refused: ${error.data.reason}`);
  } else {
    throw error;
  }
}
try {
  CrystalClass.of('32').settingWith({ symbol: '3m1' });
  throw new Error('3m1 names no setting of 32');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Parse') {
    console.log(`no setting ${error.data.input}: ${error.data.expected}`);
  } else {
    throw error;
  }
}
