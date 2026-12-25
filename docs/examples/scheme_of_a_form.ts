// The elastic constants of quartz, class 32, by classes: those that are equal or opposite, and the
// one that others determine, with the pairs of indices in Voigt's notation.

import { type ComponentClass, CrystalClass, TensorSpec } from 'symcrys';

/** The name of a component, such as c14 for xxyz. */
function name([i, j, k, l]: readonly number[]): string {
  const number = (a: number, b: number): number => (a === b ? a + 1 : 9 - (a + 1) - (b + 1));
  const pairs = [number(i, j), number(k, l)].sort((a, b) => a - b);
  return `c${pairs.join('')}`;
}

/** The names of the components of a class with their signs, each once. */
function members(one: ComponentClass): string[] {
  const signed = one.components().map((c, n) => `${one.factors()[n] < 0 ? '-' : ''}${name(c)}`);
  return [...new Set(signed)];
}

const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
const quartz = CrystalClass.of('32').standardSetting();
const classes = quartz.tensorForm(elastic).componentClasses();
for (const one of classes) {
  const terms = one.terms().map(([of, x]) => {
    return `${x < 0 ? '-' : '+'}${Math.abs(x).toFixed(1)} ${name(classes[of].components()[0])}`;
  });
  const sum = one.isIndependent() ? [] : [terms.join(' ')];
  console.log([...members(one), ...sum].join(' = '));
}
