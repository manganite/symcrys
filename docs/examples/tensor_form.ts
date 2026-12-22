// The form of the piezoelectric tensor under 321: its independent components, each with the
// components it fixes and their coefficients, and the number of its relations.

import { CrystalClass, TensorProperty } from 'symcrys';

/** The letters of the indices of a component of rank 3, from its place in a row of the form. */
function letters(component: number): string {
  const indices = [Math.floor(component / 9), Math.floor(component / 3) % 3, component % 3];
  return indices.map((index) => 'xyz'[index]).join('');
}

const setting = CrystalClass.of('32').standardSetting();
const form = setting.tensorForm(TensorProperty.spec('Piezoelectric'));
console.log(`${setting}: ${form.basis().length} independent components`);
form.basis().forEach((row, k) => {
  const name = form.parameters()[k].map((index) => 'xyz'[index]).join('');
  const terms = row.flatMap((x, component) => (x === 0 ? [] : [`${letters(component)} ${x}`]));
  console.log(`  ${name}: ${terms.join(', ')}`);
});
console.log(`${form.relations().length} relations`);
