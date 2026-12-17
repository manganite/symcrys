// What the classes of the layer share and no caller sees: the description of a value in a
// refusal, the token by which the layer makes an instance of the data the crate gave, and the
// freezing of the data an instance holds.

/** A value of a caller as a refusal names it: its `typeof`, `null`, an array, an instance of its
 * class, or an object. */
export function describe(value: unknown): string {
  if (value === null) return 'null';
  if (Array.isArray(value)) return 'an array';
  if (typeof value !== 'object') return typeof value;
  const name: unknown = Object.getPrototypeOf(value)?.constructor?.name;
  return typeof name === 'string' && name !== '' && name !== 'Object' ? `an instance of ${name}` : 'an object';
}

/**
 * The token of the layer: a constructor called with it first takes the data that follow as the
 * crate gave them, without a further call of the crate. No caller has it.
 */
export const GIVEN: unique symbol = Symbol('given');

/** An instance of `type` of the data the crate gave, made by its constructor with {@link GIVEN}. */
export function given<T>(type: Function & { readonly prototype: T }, ...data: unknown[]): T {
  return Reflect.construct(type, [GIVEN, ...data]) as T;
}

/** Freezes arrays and plain objects and everything in them; instances of the package are
 * frozen already. */
export function frozen<T>(value: T): T {
  if (typeof value === 'object' && value !== null && !Object.isFrozen(value)) {
    for (const inner of Object.values(value)) frozen(inner);
    Object.freeze(value);
  }
  return value;
}
