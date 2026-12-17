// What the classes of the layer share and no caller sees: the description of a value in a
// refusal, the token by which the layer makes an instance of the data the crate gave, and the
// freezing of the data an instance holds.

/** A value of a caller as a refusal names it: its `typeof`, `null`, or its class. */
export function describe(value: unknown): string {
  if (value === null) return 'null';
  if (Array.isArray(value)) return 'an array';
  if (typeof value !== 'object') return typeof value;
  const name: unknown = Object.getPrototypeOf(value)?.constructor?.name;
  return typeof name === 'string' && name !== '' && name !== 'Object' ? `a ${name}` : 'an object';
}

/**
 * The options of a constructor that takes the time reversal of an operation (`SymOp`,
 * `CartesianOp`) where they give one: `T`, the type of the value given, is the kind of the
 * operation made, `boolean` for a value and `undefined` for `undefined`; without the option the
 * constructor's other signature makes the kind `undefined`. `T` has no bound, so that a value
 * `true` or `false` makes the kind `boolean` and not the literal type; a type other than a
 * boolean is refused by the second part. The option is required here, so that a value
 * `undefined` stays in `T` (`boolean | undefined` of a value of that type) and is not taken for
 * an absent option.
 */
export type TimeReversalOptions<T> = { readonly timeReversal: T } & ([T] extends [
  boolean | undefined,
]
  ? unknown
  : { readonly timeReversal: never });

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
