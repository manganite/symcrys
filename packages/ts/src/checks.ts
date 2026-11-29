/**
 * Checks of what a caller passes in, shared by the entry points: wrong input is a
 * RangeError that names what is wrong, never a TypeError from deep inside the library.
 */

/**
 * A value for an error message; never throws: numbers as written (NaN, Infinity), BigInt with its
 * `n`, a function or symbol by its kind, and a value with a cycle as such.
 */
export function shown(value: unknown): string {
  if (typeof value === 'number') return String(value);
  if (typeof value === 'bigint') return `${value}n`;
  if (typeof value === 'function') return 'a function';
  if (typeof value === 'symbol') return 'a symbol';
  try {
    return (
      JSON.stringify(value, (_, v: unknown) =>
        typeof v === 'bigint'
          ? `${v}n`
          : typeof v === 'symbol'
            ? 'a symbol'
            : typeof v === 'number' && !Number.isFinite(v)
              ? String(v)
              : v,
      ) ?? String(value)
    );
  } catch {
    return 'a value that contains itself';
  }
}

/** The keys of the options of the functions that choose a setting of a point group. */
export const SETTING_KEYS = ['setting', 'axes', 'uniqueAxis'] as const;
/** The key of the options of the functions that compare numbers of a caller. */
export const TOLERANCE_KEYS = ['tolerance'] as const;

/**
 * Throws unless `options` is undefined or a plain object whose keys are all among `keys`: an
 * options argument of the wrong type and a key the function does not know (a misspelling such as
 * `uniqueaxis`, which would otherwise be ignored) are RangeErrors.
 */
export function checkOptions(options: unknown, keys: readonly string[], what: string): void {
  if (options === undefined) return;
  if (!isPlainObject(options)) {
    throw new RangeError(`${what} takes its options as an object { ${keys.join(', ')} }, not ${shown(options)}`);
  }
  const unknown = Object.keys(options).filter((k) => !keys.includes(k));
  if (unknown.length > 0) {
    throw new RangeError(
      `${what} takes the options ${keys.join(', ')}, not ${unknown.map((k) => JSON.stringify(k)).join(', ')}`,
    );
  }
}

/**
 * Throws unless every key of `record` is among `fields`: a field the function does not take (a
 * misspelling such as `timeReversl`, which would otherwise be ignored) is a RangeError that names it
 * and the fields the record takes. `what` names the record (`Operation 0`, `pointGroupOf: operation
 * 0`). Anything but an object, and an array or typed array (a matrix passed in place of a record),
 * is left to the checks of the shape, which name what a record needs.
 */
export function checkFields(record: unknown, fields: readonly string[], what: string): void {
  if (typeof record !== 'object' || record === null || Array.isArray(record) || ArrayBuffer.isView(record)) return;
  const unknown = Object.keys(record).filter((k) => !fields.includes(k));
  if (unknown.length > 0) {
    throw new RangeError(
      `${what} has the unknown field${unknown.length > 1 ? 's' : ''} ${unknown.map((k) => JSON.stringify(k)).join(', ')} (it takes ${fields.join(', ')})`,
    );
  }
}

/** The options restricted to `keys`, for a function that passes part of its options on. */
export function pick<T extends object>(options: T | undefined, keys: readonly string[]): Partial<T> | undefined {
  if (options === undefined) return undefined;
  return Object.fromEntries(Object.entries(options).filter(([k]) => keys.includes(k))) as Partial<T>;
}

/**
 * True if `test` holds for every entry of the array, a hole of a sparse array included as
 * `undefined` (`.every` skips holes, so `[1, , 3]` would pass a check of its entries).
 */
export function everyEntry<T, S extends T>(v: readonly T[], test: (x: T) => x is S): v is readonly S[];
export function everyEntry<T>(v: readonly T[], test: (x: T) => boolean): boolean;
export function everyEntry<T>(v: readonly T[], test: (x: T) => boolean): boolean {
  for (let i = 0; i < v.length; i++) if (!test(v[i])) return false;
  return true;
}

/** Throws unless `v` is an array of `length` finite numbers. */
export function checkNumbers(v: unknown, length: number, what: string): asserts v is readonly number[] {
  if (!Array.isArray(v) || v.length !== length || !everyEntry(v, (x) => typeof x === 'number' && Number.isFinite(x))) {
    throw new RangeError(`${what} must be ${length} finite numbers, not ${shown(v)}`);
  }
}

/** True for a plain object: `{ … }` or one without a prototype, not an array, a Map or a Date. */
export function isPlainObject(v: unknown): v is Record<string, unknown> {
  if (typeof v !== 'object' || v === null) return false;
  const proto = Object.getPrototypeOf(v) as unknown;
  return proto === Object.prototype || proto === null;
}

/** Throws unless `v` is a plain object. */
export function checkObject(v: unknown, what: string): asserts v is object {
  if (!isPlainObject(v)) throw new RangeError(`${what}, not ${shown(v)}`);
}

/**
 * `result`, if every number in it is finite; otherwise a RangeError of `who` that says that the
 * result cannot be represented: a value beyond the range of a double (about 1.8·10³⁰⁸) where the
 * input is finite.
 */
export function representable<T>(result: T, who: string): T {
  const stack: unknown[] = [result];
  while (stack.length > 0) {
    const x = stack.pop();
    if (typeof x === 'number') {
      if (!Number.isFinite(x)) {
        throw new RangeError(
          `${who}: the result cannot be represented: it, or a value on the way to it, lies beyond the range of a double (about 1.8e308)`,
        );
      }
    } else if (Array.isArray(x)) {
      // One by one: a spread of a long list would exceed the arguments an engine takes.
      for (const y of x) stack.push(y);
    } else if (x !== null && typeof x === 'object') {
      for (const y of Object.values(x)) stack.push(y);
    }
  }
  return result;
}

/**
 * Throws a RangeError for a call with more arguments than the function takes (`most`), naming it
 * under its exported name `what`: a surplus argument is no part of the call a caller meant.
 */
export function checkArgumentCount(what: string, argumentCount: number, most: number): void {
  if (argumentCount > most) {
    const takes = most === 0 ? 'no arguments' : most === 1 ? 'one argument' : `at most ${most} arguments`;
    // Three arguments are those that map, filter and forEach pass to a function given to them.
    const hint = argumentCount === 3 ? `; passed to map or filter, wrap it: (x) => ${what}(x)` : '';
    throw new RangeError(`${what} takes ${takes}, not ${argumentCount}${hint}`);
  }
}
