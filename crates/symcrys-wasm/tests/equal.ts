// The equality of two types for the usage files: `Equal<A, B>` is `true` exactly where `A` and `B`
// are the same type, so that a check `const t: Equal<typeof x, T> = true` fails where an
// overload wider or narrower than the one meant is chosen, where an assignment would pass.

/** `true` where `A` and `B` are the same type, `false` otherwise. */
export type Equal<A, B> =
  (<X>() => X extends A ? 1 : 2) extends <X>() => X extends B ? 1 : 2 ? true : false;
