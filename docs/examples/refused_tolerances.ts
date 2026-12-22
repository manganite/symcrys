// Tolerances of points on both sides of what is taken: above 0 and below 1/2.

import { PlaneGroup, SymcrysError } from 'symcrys';

const p3 = PlaneGroup.of('p3').standardSetting();
for (const tolerance of [0.49, 0.5, 0, -0.1]) {
  try {
    const letter = p3.wyckoffPosition([0.3, 0.6], { tolerance }).letter();
    console.log(`${tolerance.toFixed(2)}: position ${letter}`);
  } catch (error) {
    if (error instanceof SymcrysError && error.kind === 'InvalidTolerance') {
      const { value, kind, bound } = error.data;
      console.log(
        `${value.toFixed(2)}: refused, for ${kind} above 0 and below ${bound.toFixed(2)}`,
      );
    } else {
      throw error;
    }
  }
}
