// The spellings of a symbol that a key is read from, and a symbol of no group of the family.

import { CrystalClass, SymcrysError } from 'symcrys';

// The short and the full symbol, the printed cubic spelling, the overbar as a minus sign, as a
// combining overline and in LaTeX, and the Schoenflies symbol.
for (const text of ['m-3m', '4/m -3 2/m', 'm3m', 'm−3m', 'm3̅m', 'm\\bar{3}m', 'Oh']) {
  console.log(`${text} reads as ${CrystalClass.of(text)}`);
}
try {
  CrystalClass.of('5m');
  throw new Error('5m is refused as a text of no crystal class');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Parse') {
    console.log(`refused: ${error.data.input}`);
  } else {
    throw error;
  }
}
