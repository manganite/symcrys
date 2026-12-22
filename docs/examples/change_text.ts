// The text of a change of coordinates (P, p), in the concise notation and in other spellings, its
// matrix P and its origin shift p, and the same change made from the two.

import { CoordinateChange } from 'symcrys';

const change = CoordinateChange.parse('(a - b, a + b, 2c; 0, 0, 1/2)');
console.log(`${change}`);
for (const row of change.linearPart()) {
  console.log(`  P: ${row.join(' ')}`);
}
console.log(`  p: ${change.originShift().join(' ')}`);
const made = new CoordinateChange(change.linearPart(), change.originShift());
if (!made.equals(change)) throw new Error('P and p make the change');
console.log(`made from P and p: ${made}`);
for (const text of ['b, c, a', '1/2a+1/2b,-1/2a+1/2b,c', '(b, a, c̄)']) {
  console.log(`${text} is ${CoordinateChange.parse(text)}`);
}
