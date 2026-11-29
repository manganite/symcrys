/**
 * The distance of `wyckoffDistances` to a point position in a sheared basis is right within the
 * accuracy the numbers given allow: in a basis B whose reduction needs large multiples, the answer
 * moves by up to about 2ε·|B|·|δ| when the entries of B are rounded by ε, δ the lattice coordinates
 * of the residual to the nearest translate. The distance of symcrys lies within that of the exact
 * distance for the doubles given.
 *
 * The exact distance is computed in the test, in integers: p2 has its point positions at 0 and 1/2,
 * so every number is a dyadic rational; B, the point and the translate are scaled by powers of 2 to
 * integers, the lattice is reduced exactly (Lagrange–Gauss on the integer Gram matrix), and the
 * nearest translate is sought within ±3 of the coordinates in the reduced basis, truncated to
 * integers (the nearest lies within about ±1.2 of them in a reduced basis).
 */

import { describe, expect, it } from 'vitest';
import * as plane from '../plane.js';

/** A finite double as an integer times a power of 2. */
function dyadic(x: number): { m: bigint; e: number } {
  if (x === 0) return { m: 0n, e: 0 };
  let e = 0;
  let v = x;
  while (!Number.isInteger(v)) {
    v *= 2;
    e -= 1;
  }
  return { m: BigInt(v), e };
}

const shift = (m: bigint, by: number) => (by >= 0 ? m << BigInt(by) : m >> BigInt(-by));

/** The exact distance of p to the translates of c in the basis B, and |δ| of the nearest, for a p2 position c ∈ {0, 1/2}². */
function exactDistance(basis: number[][], p: number[], c: number[]): { d: number; delta: number } {
  const all = [...basis.flat(), ...p, ...c].map(dyadic);
  const k = -Math.min(0, ...all.map((x) => x.e));
  const big = (x: number) => {
    const t = dyadic(x);
    return shift(t.m, t.e + k);
  };
  // Everything times 2^k: B̂ = 2^k·B, q̂ = 2^k·(p − c); a translate n is 2^k·n.
  const b = basis.map((r) => r.map(big));
  const q = p.map((x, i) => big(x) - big(c[i]));
  const one = 1n << BigInt(k);
  const gram = (u: bigint[], v: bigint[]) =>
    (b[0][0] * u[0] + b[0][1] * u[1]) * (b[0][0] * v[0] + b[0][1] * v[1]) +
    (b[1][0] * u[0] + b[1][1] * u[1]) * (b[1][0] * v[0] + b[1][1] * v[1]);
  // Lagrange–Gauss on integer coefficient vectors.
  let [u, v] = [
    [1n, 0n],
    [0n, 1n],
  ];
  for (;;) {
    if (gram(u, u) > gram(v, v)) [u, v] = [v, u];
    const num = gram(u, v);
    const den = gram(u, u);
    const m = (2n * num + (num >= 0n ? den : -den)) / (2n * den);
    if (m === 0n) break;
    v = [v[0] - m * u[0], v[1] - m * u[1]];
  }
  // q̂ = x·u + y·v (times 2^k): Cramer, rounded.
  const det = u[0] * v[1] - u[1] * v[0];
  const x0 = (q[0] * v[1] - q[1] * v[0]) / (det * one);
  const y0 = (u[0] * q[1] - u[1] * q[0]) / (det * one);
  let best: { d2: bigint; delta: bigint[] } | undefined;
  for (let i = x0 - 3n; i <= x0 + 3n; i++)
    for (let j = y0 - 3n; j <= y0 + 3n; j++) {
      const delta = [q[0] - (i * u[0] + j * v[0]) * one, q[1] - (i * u[1] + j * v[1]) * one];
      const d2 = gram(delta, delta);
      if (!best || d2 < best.d2) best = { d2, delta };
    }
  // d = sqrt(d2)/2^(2k): d2 is (2^k)² times the Gram of the scaled vectors.
  const d = Math.sqrt(Number(best!.d2)) / 2 ** (2 * k);
  const delta = Math.max(...best!.delta.map((x) => Math.abs(Number(x)))) / 2 ** k;
  return { d, delta };
}

describe('wyckoffDistances of the plane at point positions in sheared bases (#333)', () => {
  it('p2 in bases sheared by up to ten unimodular steps: within the accuracy of the basis given', () => {
    let seed = 333;
    const rnd = () => (seed = (seed * 1103515245 + 12345) % 2 ** 31) / 2 ** 31;
    let cases = 0;
    for (let n = 0; n < 60; n++) {
      let u = [
        [1, 0],
        [0, 1],
      ];
      for (let s = 0; s < 1 + Math.floor(rnd() * 10); s++) {
        const k = Math.floor(rnd() * 7) - 3 || 1;
        u =
          rnd() < 0.5
            ? [[u[0][0] + k * u[1][0], u[0][1] + k * u[1][1]], u[1]]
            : [u[0], [u[1][0] + k * u[0][0], u[1][1] + k * u[0][1]]];
      }
      const th = rnd() * Math.PI;
      const [a, b] = [1 + rnd(), 1 + rnd()];
      const d = [
        [Math.cos(th) * a, -Math.sin(th) * b],
        [Math.sin(th) * a, Math.cos(th) * b],
      ];
      const basis = [0, 1].map((i) => [0, 1].map((j) => d[i][0] * u[0][j] + d[i][1] * u[1][j]));
      const p = [rnd(), rnd()];
      const largest = Math.max(...basis.flat().map(Math.abs));
      for (const row of plane.wyckoffDistances('p2', { point: p }, { basis })) {
        if (row.multiplicity !== 1) continue;
        const c = row.coordinates[0].split(',').map((t) => (t === '1/2' ? 0.5 : 0));
        const exact = exactDistance(basis, p, c);
        const conditioning = 2 * Number.EPSILON * largest * exact.delta;
        expect(Math.abs(row.distance - exact.d), `${JSON.stringify(basis)} ${p} ${row.letter}`).toBeLessThanOrEqual(
          conditioning + 4 * Number.EPSILON * exact.d,
        );
        cases++;
      }
    }
    expect(cases).toBe(240);
  });

  it('a nearest point of a line too far along it to be given is named as such, not as Infinity translations (#333)', () => {
    expect(() =>
      plane.wyckoffDistances(
        'pm',
        { point: [0.1, 0.2] },
        {
          basis: [
            [1e300, 1e-308],
            [0, 1e-300],
          ],
        },
      ),
    ).toThrow(/lies 2\^52 or more lattice translations along the line/);
  });
});
