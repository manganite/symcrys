// The JSON of a result for the Python layer (bundle-python.mjs, `__symcrys.call`). JSON writes a
// number that is not finite as null, which Python would read as nan; a function of symcrys gives a
// RangeError for a result it cannot represent, so such a number here is a fault of symcrys, an
// Error, which Python raises as SymcrysInternalError (GUIDE.md, "The Python layer").

/**
 * `{ result }` as JSON, or an Error if the result holds a number that is not finite.
 * @param {string} name the function called
 * @param {unknown} result its result
 * @returns {string}
 */
export function resultJson(name, result) {
  return JSON.stringify({ result }, (_key, value) => {
    if (typeof value === 'number' && !Number.isFinite(value)) {
      throw new Error(`${name}: the result holds the number ${value}, which JSON cannot carry: a fault of symcrys`);
    }
    return value;
  });
}
