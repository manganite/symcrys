// resultJson, the guard of the Python boundary (python-result.mjs): a result with a number that is
// not finite is an Error, never JSON with null.

import { describe, expect, it } from 'vitest';
import { resultJson } from './python-result.mjs';

describe('resultJson', () => {
  it('writes a result of finite numbers as JSON', () => {
    expect(resultJson('f', [[1, 0.5], { a: -2 }])).toBe('{"result":[[1,0.5],{"a":-2}]}');
    expect(resultJson('f', undefined)).toBe('{}');
  });

  for (const x of [Infinity, -Infinity, NaN]) {
    it(`refuses ${x} anywhere in the result with an Error, not a RangeError`, () => {
      for (const result of [x, [1, x], { a: [{ b: x }] }]) {
        let error;
        try {
          resultJson('rotateTensor', result);
        } catch (e) {
          error = e;
        }
        expect(error).toBeInstanceOf(Error);
        expect(error).not.toBeInstanceOf(RangeError);
        expect(String(error)).toMatch(/rotateTensor: the result holds the number/);
      }
    });
  }
});
