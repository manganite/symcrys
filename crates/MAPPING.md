# Mapping of the API to the bindings

This file maps every public item of the crate `symcrys` to its counterpart in the Python package
(`crates/symcrys-py`) and in the npm package (`crates/symcrys-wasm`), or records its exclusion with
the reason. It applies the rules of [`GUIDE.md`](../GUIDE.md) §5, "Bindings"; where they leave a
choice, the choice is stated here and the decisions taken are listed at the end. The coverage
test of the bindings reads this file and holds both bindings against it, and a change of the public
API of the crate changes this file in the same pull request
([`changes.md`](../docs/process/changes.md)).

The file describes the crate as it is. A row whose note says "a change of the crate before the
bindings" changes with that change, in its pull request; the plan of the bindings lists those
changes.

## How to read it

Each section below holds one table with four columns:

- **Rust**: the item by its one public path, relative to the crate root, in backticks. There is a
  row for every module, struct, enum, trait, type alias, constant and free function,
  `#[doc(hidden)]` ones included; for every inherent method (one row per name, whatever the number
  of impl blocks) and associated constant; for every public field (a tuple field by its index,
  `Hkl::0`); for every item of a public trait; for every variant of an enum whose variants carry
  data, and every variant of `Error`; for every `From` and `TryFrom` impl of a public type, written
  `impl From<A> for B` with `A` and `B` by their public paths without generic arguments where they
  are types of the crate, and as Rust writes them otherwise
  (`impl TryFrom<lattices::CellParameters> for lattices::LatticeBasis`,
  `impl From<Matrix> for [[T; N]; N]`), primitive sources included; and for every `Neg` impl of a
  type whose members have rows. The variants of an enum without data have no rows: they are the
  members of its counterpart by rule E or K. The other standard traits have no rows: the note of
  the row of a type lists those the type implements at its end, after `Traits:` and in this order
  (`Display`, `FromStr`, `Error`, `Eq` or, where the type is not `Eq`, `PartialEq`, `Hash`, `Ord`,
  `Default`, `Neg`), and they map by the table of rule T; a type whose row has a mark for both
  bindings lists none. A trait that has no counterpart in a binding is excluded after the list, in
  parentheses, with its reason: `Traits: Display, Error, PartialEq (Python, TypeScript: no
  PartialEq — an exception compares by identity; …).` `Debug`, `Clone`, `Copy` and the impls of
  the optional feature `serde` have no counterpart: the values of the bindings are immutable,
  their `repr` lists their fields, and the forms of `serde` are no API of a binding.
- **Python** and **TypeScript**: the name and shape of the counterpart in the notation of the
  stubs (for Python 3.10, `Generic[K]`) and of the declarations, a method without its receiver
  unless the receiver is typed (`self: Setting[AffineGroupKey]`, `this: Setting<…>`,
  decision 3). `static` marks a member of the class; `X(…)` (Python) and `new X(…)` (TypeScript)
  a constructor. Overloads are separated by `;`. `—` means no counterpart.
- **Note**: what the rules do not show, the families a method of `Setting` exists for, and the
  marks the coverage test reads at the start of a note:
  - **Excluded:** no counterpart in the binding whose column shows `—` (in both where both do),
    with the reason.
  - **Folded:** the item is part of another counterpart: a `_with` function of its `fn` (rule O),
    an options type of the keyword arguments it builds, the tolerance type of the number
    parameter `tolerance`, a `From` or `TryFrom` whose counterpart is a method of its source,
    the conversion the crate also names (rule C).
  - **Native:** the counterpart is a value or an operation of the language, nothing the package
    defines (`bool`, `None`; in Python `Fraction` and its operators, the iteration of an enum).
  - **Array:** the counterpart is an array of rule N (`Matrix`, `Vector`).

  A mark applies to both bindings, unless the note names one of them right after it
  (`**Native:** Python: …`): then to that one only. A binding for which a row is excluded shows
  `—`, and a binding that shows `—` has the mark Excluded or Folded for it. A type whose row has a
  mark for both bindings covers its members, fields, items and its `Neg` impl: they have no rows.
  A conversion of such a type has its row.

**The coverage test** holds the crate and the bindings to this file, in both directions
([`changes.md`](../docs/process/changes.md)).

- **The crate:** `tests/api_mapping_audit.rs` reads the public API of the crate from the JSON
  output of rustdoc and checks that every item that gets a row has exactly one and that every row
  names an item; that the `Traits:` of the row of every struct and enum are the standard traits of
  the list above that the type implements; that every enumeration without data has `ALL`, its own
  or, for a key, that of `CatalogueKey`; and that no binding enables the crate's feature `serde`,
  by the features Cargo resolves for each binding. It writes and holds
  [`members.txt`](members.txt), the members of the keys and enumerations of the crate: for each
  enumeration without data whose row has no mark for both bindings, and for `MagneticPointGroup`
  by decision 5, one line per member with the path of the type, the name of the member and its
  value (the text of `Display` where the type has it, else the name; the symbol of a key), in the
  order of `ALL`, computed by calling the crate and checked against the variants that the JSON
  lists.
- **Each binding:** a test (`crates/symcrys-py/tests/test_mapping.py`,
  `crates/symcrys-wasm/tests/mapping.test.js`) checks in the installed package that
  - every row it is to bind has its counterpart. A row is to be bound in a binding unless its
    mark, or that of the type it is a member of, applies to that binding;
  - every trait that the row of a bound type lists, but those it excludes for the binding, has
    its counterpart by rule T: in Python the protocol defined by a class of the package
    (`__str__`; a constructor that takes a `str`, `parse` or, for an enum, `_missing_`; `__eq__`;
    `__hash__`; `__lt__`, `__le__`, `__gt__` and `__ge__`; `default` or `identity`; `__neg__`), an
    exception class for `Error`, an enum's own equality and hash; in TypeScript the member of the
    table, of the class or, where the counterpart is no class, of the namespace of its name.
    A native class (PyO3) shows all six rich comparisons as soon as it has one, and its
    constructor any arguments: for these the stub of the class decides, which `stubtest` holds to
    the class.
    Conversely, a Python class of the package has these protocols only where its type has the
    trait;
  - every bound key and enumeration has the members that `members.txt` lists: in Python the
    members of the `enum.Enum`, with their names, values and order; in TypeScript the string
    literals of the union of rule E, and for a key its symbols: `ALL` in their order, `of(symbol)`
    the key that writes the symbol, and the union of the symbols (`CrystalClassSymbol`);
  - every item of the bindings only (the section of that name) is in the package;
  - every name the package exports (in Python the names in `__all__` of the package and of each
    of its modules whose names do not begin with `_`, every such module being the counterpart of a
    row; in TypeScript the exports of the entry, values and types), and every public member of an
    exported class or namespace (in Python the attributes and the fields annotated without a
    default, whose names do not begin with `_`, of its classes that the package defines; in
    TypeScript the members declared in the package or present at run time, but private ones), is
    the counterpart of a row to bind, of a trait it lists or of a member of a key or enumeration,
    or an item of the bindings only. In Python, what a module defines as its own (a class or a
    function whose `__module__` it is) is in its `__all__`. In TypeScript a member keyed by a
    symbol (`Symbol.iterator`, `Symbol.hasInstance`, Node's `util.inspect.custom`) is a protocol of
    the language and no member of the API, and the error class's own `name`, `message`, `stack`
    and `cause` are those of `Error`.

  What a binding does not bind yet is listed in its `tests/missing.txt`, one line each, sorted,
  and the test requires the list to be exactly these lines; binding an item removes its line:
  - `path`: a row to bind, by its path in the column **Rust**. The line of a type covers its
    traits;
  - `path: Trait`: a trait that the row of a bound type lists, without its counterpart
    (`crystal_classes::CrystalClass: Ord`);
  - `[only] name`: an item of the bindings only, by its name as the test reads it;
  - `path (overload: label)`: a signature of a bound row that the binding does not declare yet,
    one line per signature, the label saying which (`Setting::site_symmetry (overload: exact
    point)`). The cell of the row names its signatures separated by `;`; the test of each binding
    counts the signatures that it gives the member (the declarations of the npm package; in
    Python the overloads of the stub of a native class or of the source of a class of the layer,
    one for a member without overloads) and requires the signatures of the cell to be those
    declared and those listed, no more and no fewer, of a cell of one signature as well, of a
    member and of a constructor; in Python but for a conversion whose counterpart is one signature
    of a constructor, whose own row names them all (`impl From<TensorSpec> for
    MagneticTensorSpec`). What has no cell of a row has no signatures to compare: the counterpart
    of a trait (`Rational.parse`) and an item of the bindings only (`fromJSON`). A line of a
    row that is not bound, or whose cell names one signature, is refused (the line of the row
    covers its signatures). The test of the npm package also requires each receiver that the
    declarations type (`this: Setting<…>`) to be one that the cell names, of the key types the
    package binds (a union of the cell without those not bound yet), so that a receiver of
    several families does not take the calls of a family with an overload of its own.

  The members of a bound key or enumeration and the exports have no lines: they are exact once
  bound.

**Reading a counterpart.** The test of a binding reads the counterpart from the beginning of the
cell, inside the backticks; the rest of the cell (arguments, types, overloads after `;`) is not
read. The forms, in this order:

- `module symcrys.x` (Python): that module. `namespace x` and `const x` (TypeScript): an exported
  value. The cell `symcrys` (TypeScript): the package itself, which exports the items of a module
  flat.
- `class X`, and in Python a type alias `X = …`: a name the package exports, in Python from the
  module of the row's item (that of the nearest module in its path, `symcrys` at the root of the
  crate). A Python cell `class X(…): a: T, b: U` names the fields `a` and `b` as well, members of
  `X`. `type X` and `interface X` (TypeScript): a type the declarations export.
- `kind: 'V'` and `{ kind: 'V'; … }` (TypeScript): a variant, which the property `kind` of the
  type of the parent row admits. A cell `kind: 'V', data: { … }` (the errors of rule X) names the
  member `data` of that type as well.
- `x.y, x.z: T`: several names, each read by these forms.
- `X.y` (`X.y(…)`, `X.y: …`): the member `y` of the exported class, namespace or module `X`.
- `X(…)` (Python, `X` capitalised) and `new X(…)` (TypeScript): a constructor, the class `X`.
- `y(…)`, `y: T`, `static y…`, `readonly y…`: the member `y` of the counterpart of the parent row:
  the row of the type the item belongs to (its path without the last segment; for a conversion
  `impl From<A> for B`, the row of `B`). Where the parent is a module, `y` is a name the module
  exports; where its counterpart is a union of types (a sealed trait), each of them has `y`.

A name `X` of a class, alias or module that a row of this file names is looked up in the module of
that row. A member in Python is an attribute of the class (a method, a property, a slot, a
constant) or a field the class annotates. In TypeScript, what exists only as a type (an interface,
a type alias, a property of instances) is checked in the declarations, everything else also in
the exports at run time; a member of a type that is no class but has a namespace of its name (the
fields of `MonoclinicCell`, decision 12) is a property of the type or a member of the namespace.
A cell that these forms do not read fails the test of its binding.

The families are abbreviated in the notes: CC crystal classes, MPG magnetic point groups, PPG plane
point groups, PG plane groups, FG frieze groups, LPG point groups of the line, LG line groups.

## The rules applied

These letters name how `GUIDE.md` §5, "Bindings", applies to the kinds of items; the rows refer
to them.

- **Rule N, numbers.** In the Python stubs, results are `IntArray`, `FloatArray` and
  `FractionArray`: `numpy.typing.NDArray` of `int64`, `float64` and of `object` holding
  `Fraction`, one dimension for a vector (`Vector<T, N>`, `[T; N]`), two for a matrix
  (`Matrix<T, N>`, `[[T; N]; N]`), not writeable. Inputs are `IntArrayLike`, `FloatArrayLike` and
  `FractionArrayLike`: an array or nested sequences of the right shape, of `int`; of `float`
  (`int` entries allowed, a sequence that mixes `int` and `float` being floating point, as NumPy
  promotes it); of `int` and `Fraction`, or an array of `int64` or of `object` (exact). An array is
  any object that NumPy reads as one (`__array__`: an array of NumPy, a series of pandas), read as
  its entries; an entry is read by its type, NumPy's integers as `int` and its floating-point
  scalars of every precision as `float`, and `bool`, also NumPy's, is no number, where a `bool` is
  taken NumPy's as well (`numpy.bool_`, as `time_reversal` or an option of a kind); NumPy's times
  and durations (`numpy.datetime64`, `numpy.timedelta64`) are no numbers in any unit; a number where
  a vector or a matrix is asked, a sequence where a number is asked and an array of another number
  of dimensions are a wrong shape (`ValueError`), any other value a wrong type. A masked array
  (`numpy.ma.MaskedArray`, or another subclass of `numpy.ndarray` whose `mask` is a boolean, or one
  for each entry) is read as an array where no entry is masked; a masked entry, wherever it stands,
  is a missing value and a `ValueError`, whatever value the mask hides, since the class is taken and
  the mask is not. A value with a unit, its attribute `unit` or `units` that is an object with
  powers (Astropy, pint, unyt), or that of the array it holds as `data` (xarray), is a `TypeError`
  wherever it stands, as a duration of NumPy is, since the unit says what kind of value the numbers
  are; the dimensionless unit without a scale, that of a ratio of two lengths, is none, and the mask
  of such an object, or of its `data`, is read as that of an array. An object that is no array of
  NumPy itself (a table of pandas), of which NumPy makes floating-point numbers, is an overflow
  where one of them is 2⁵³ or more in magnitude, also where it was a floating-point number before,
  since nothing tells it from a rounded integer; an array of NumPy is read as it is. A list of the
  crate in an input is a `Sequence`. In TypeScript every array of this file is `readonly`, in inputs
  and results alike, so that a result can be passed back: `number[]` stands for `readonly number[]`,
  `number[][]` for `readonly (readonly number[])[]`, `Rational[]` likewise, and a list of objects as
  well (`WyckoffPosition[]` for `readonly WyckoffPosition[]`); every list of a result is frozen,
  lists of objects included, so that no caller changes what the package gave.
  Integers are `int` and `number`, `f64` is `float` and `number`, `Rational` is `Fraction` and
  `Rational`. An integer beyond the range of `i64`, in TypeScript one beyond ±(2⁵³ − 1), in the
  input or in a result, and, where a `Fraction` is taken, a `Fraction` with a part of magnitude
  2⁶³ or more are refused as the crate's `Overflow` (`OverflowError`, kind `Overflow`), and so is in
  Python an `int` beyond 2⁵³ that no `float` holds where floating point is taken; a part of
  a `Fraction` that is no `int`, and in TypeScript a `number` that is no integer, or `NaN`, where
  an integer is asked, is a `TypeError`. Where the crate takes exact or floating-point input in
  one method (`Point`, `T: Real`), the type of the entries decides (decision 8). The exact and
  the floating-point overloads of the stubs overlap for sequences of `int`: the exact overload
  comes first, so that `int` input is exact, and carries, as mypy reports the overlap at the
  first of the two, `# type: ignore[overload-overlap]`. The nested sequences of
  an input type are one `Sequence` of entries or rows (`Sequence[int | Fraction | Sequence[int |
  Fraction]]`), so that mypy reads a literal list of an `int` and a `Fraction` as the input it is.
- **Rule K, keys.** A key type (`CrystalClass`, …) is an `enum.Enum` in Python whose members are
  named as the variants and whose values are the symbols as the crate writes them (`Display`),
  made by `CrystalClass("4/mmm")` from any text the crate reads (`FromStr`, through `_missing_`),
  defined in the order of `CatalogueKey::ALL`. In TypeScript it is a class whose instances are
  module-level singletons made from static data, one per key, so that `===` holds for equal keys
  (decision 11); `CrystalClass.of(symbol: string)` gives the one a text names, from any text the
  crate reads, and the class has no static member per key; `toString()` returns the written
  symbol, typed as the union of the family's written symbols, named `CrystalClassSymbol`
  (`PlaneGroupSymbol`, …), which in Python types the `value` as a `Literal` union. The four
  functions of the settings stay as in the crate; the query of `setting_with` is keyword arguments
  or an options object with the criteria of the family only.
  The members, the symbols and the unions of symbols of the keys in a binding are generated from
  the crate by a script, and a test holds them equal to the crate (`GUIDE.md` §5, "Bindings",
  "Keys"): the script reads `members.txt`, which the crate's test writes from `ALL` and `Display`
  and holds equal to the crate, and comes with the first key or enumeration a binding binds (in
  TypeScript `crates/symcrys-wasm/scripts/members.mjs`, which the build runs to write the frozen
  arrays of the names and of the values of the members, `ts/members.ts`, that the singletons of
  the keys and `ALL` are made of, and to check the unions, written out where the modules of the
  layer declare them (decision 24), which it writes when run alone; a union that is stale or of
  another form fails the build); the coverage test holds the members of every bound key and
  enumeration to the same file. In Python a variant that begins with `_` because its symbol begins
  with a digit, a name that Python reads as private and `stubtest` skips, writes that digit as an
  English word and keeps the rest of its name (`GUIDE.md` §5, "Bindings", "Keys"): `One` (`1`),
  `Two22` (`222`), `FourMm` (`4mm`), `SixOverMmm` (`6/mmm`), `Three21P` (`321'`); every other
  member is named as its variant. In Python the script is `crates/symcrys-py/scripts/members.py`,
  which writes the members of each key and enumeration that a module of the package declares, and
  the union of the symbols of each key, `CrystalClassSymbol = Literal["1"] | Literal["-1"] | …`,
  one `Literal` per symbol, so that it is a union at run time as `stubtest` asks of a union, where
  the module declares them; the coverage test holds both to `members.txt` by that scheme.
- **Rule E, enumerations.** An enum without data that is no key is an `enum.Enum` in Python,
  members named as the variants, defined in the order of its `ALL`; the value of a member is the
  text of `Display` where the type has one, else the name of the variant. In
  TypeScript it is a union of string literals of the variant names. The methods and constants of
  an enum that is no key, with data or without, are in TypeScript functions and constants of a
  namespace of the same name (`CrystalSystem.crystalFamily('Cubic')`), its `Display` and `FromStr`
  the functions `format` and `parse` of that namespace (decision 12). Its members and their values
  in a binding are generated from the crate and held equal to it as those of the keys (rule K). A
  member crosses the boundary as the name of its variant in both bindings, which the native
  module reads as that variant (in TypeScript decision 20); in Python the class has `__str__`,
  its reading from a text (`_missing_`) and the order of its members only where the type has the
  trait (rule T).
- **Rule D, enums with data.** An enum whose variants carry data is, in Python, a class with one
  immutable subclass per variant, nested in it (`LatticeCell.MP(cell)`), matched with `match`
  (`__match_args__`); in TypeScript a union of readonly objects told apart by `kind`, the name of
  the variant, whose namespace has `fromJSON` where a variant holds a class (`Eigensymmetry`). A
  field of a tuple variant is named after its type (`monoclinic_cell`, `monoclinicCell`)
  (decision 10). `Voigt` is the one exception: an array whose shape is the variant (decision 9).
- **Layers in each language.** Over the native module that PyO3 or wasm-bindgen builds, each
  package has modules of its own language for what the generated code cannot be, which delegate
  every question to the native module, compute nothing, and are part of the binding and of its
  audit (`docs/process/audits.md`, the audit **Bindings**). In Python (a mixed maturin project): the
  enums with `_missing_` (rules K and E), the classes of rule D, the generic classes of rule G,
  which are Python classes delegating to native ones, and the exception classes of rule X
  (`OverflowError` has two bases). A native class that is itself generic needs
  `__class_getitem__`, so that it is subscriptable at run time and `stubtest` accepts the stubs.
  In TypeScript: the classes, their generics and overloads (rules G and S), the singletons of the
  keys (rule K), the error class (rule X) and the namespaces of functions over unions (rules E
  and D), written in TypeScript (`ts/`) and compiled by `tsc` with their declarations into the
  published folder (`dist/`), typed against the declarations that wasm-bindgen generates, so that
  every call of the native module is checked.
- **Boundary types.** Each binding converts into types of its own (`GUIDE.md` §5, "Bindings"):
  no binding enables the crate's feature `serde`, which `tests/api_mapping_audit.rs` checks in
  their manifests.
- **Rule R, results.** A struct with public fields only is, in Python, an immutable class with
  those attributes and, in TypeScript, a readonly plain object (an interface), unless a field
  holds a class, which makes it a class. A struct with methods or a text form is an immutable
  class in both, its methods those of the crate. In TypeScript a class holds its data as plain
  values, but for the values of rule Q that hold the crate's value in the module, and every class
  of plain values has `toJSON()` and a static `fromJSON()`: a key writes its symbol and is read
  back as its singleton, a `Setting` writes its text form and is read by
  `Setting.fromJSON(K, json)`, any other class writes its fields; `fromJSON` checks shape and types
  and makes the value through the crate where the crate has a constructor; a value held in the
  module writes the data it was made from and is made again by `fromJSON` (decision 16). Keys
  compare by `===`, every other class by `equals()` (decision 11). A list, a slice or an iterator
  of the crate is a `list` or an array; `Option` is `X | None` and `X | undefined`. In Python
  every value is immutable, so that `copy.copy` and `copy.deepcopy` give it back as it is, or make
  it again as its constructor does; `pickle` makes a value again by the constructor that the crate
  makes it of (its parts or its text, `__reduce__`), so that a result that only the crate makes,
  without such a constructor (`SiteSymmetry`, `CrystalForm`, …), is not pickled.
- **Rule Q, what a question is asked of.** Keys, settings, `Hkl`, `Uvw`, `Hkil`, `Uvtw`, cells,
  `LatticeBasis` and `CoordinateChange` are immutable objects holding their data as plain values. In
  TypeScript a value that the crate prepares or checks within a tolerance when it is made
  (`AffineGroup`, `CartesianGroup`, `PointGroupMap`, `Tensor`, `OrthogonalMatrix`) holds the
  crate's value in the WebAssembly module instead, so that it is not made and checked again for
  every question; the garbage collector releases it (weak references of wasm-bindgen), and the
  caller need not: the `free()` and `[Symbol.dispose]` that wasm-bindgen generates are no part of
  the declared API. The `CartesianGroup` and the `PointGroupMap` of a setting are handles to
  static data of the crate, of which only the handle is released.
- **Rule G, generic types.** A type generic over a key or a kind of site keeps that parameter
  (`Setting[K]`, `SiteSymmetry[X, O]`, `Identified[K]`), declared covariant
  (`TypeVar("K", covariant=True)`), so that a `Setting[CrystalClass]` is a
  `Setting[PointGroupKey]`; a const parameter `N` is no type parameter of a binding: the
  dimension is the length of the data, and where input does not give it, a parameter `dimension`
  (decision 2). `SymOp` is generic over its time-reversal and translation parts, `CartesianOp`
  and `CartesianGroup` over the time reversal of the operations (decision 4), the default of
  each `None` (`undefined`), and a method that the crate gives for one kind only is typed on its
  receiver (`self: CartesianGroup[None]`, `this: CartesianGroup<undefined>`); in TypeScript the
  constructors type the kind from the value given, `boolean` of `true` or `false`, so that the
  parameter has no bound in the declarations; the aliases `PointOp` and `AffineOp` give the time
  reversal the default `None`
  (PEP 696, `TypeVar("T", default=None)` of `typing_extensions` for type checkers, a type variable
  without a default at run time, so that the package needs no `typing_extensions`), so that a bare
  `PointOp` passes `mypy --strict`. A method that the crate gives for some families only, or
  whose result type depends on the family, is typed on its receiver with one overload per family
  (`Identified[CrystalClass] | Identified[PlanePointGroup]` where no receiver tells the family).
- **Rule O, options.** A `fn` and its `fn_with` are one function: the tolerance or the options are
  keyword-only arguments with the crate's default (`EPSILON`) in Python and an options object in
  TypeScript; a constructor `new` and `new_with` likewise. A tolerance is a number; its kind is
  that of the parameter and the crate validates it. In Python a tolerance is a keyword argument
  whose absence the crate fills with its default: the stubs (`tolerance: float = ...`) and the
  docstrings name `EPSILON`, the binding copies no value of the crate, and the signature at run
  time shows `tolerance=...`, as PyO3 writes a default that is no literal; this holds for every
  tolerance. An options type of the crate
  (`WyckoffDistanceOptions`, `SettingQuery`) is folded into the keywords it builds. An option of
  a name the function does not take is a `TypeError` that names it and the options the function
  takes (in Python the language's own, of a keyword argument; in TypeScript one function of the
  layer reads every options object, the query of `settingWith` included, whose criteria are its
  options: `the options have no option axes: the options are symbol`, `the option symbol must be
  a string`); in TypeScript the options are a plain object of its own properties, and a `Map`, an
  instance of a class or an object that would give its options through its prototype is a
  `TypeError`; every option is declared `?: T | undefined`, so that a caller whose types read
  `exactOptionalPropertyTypes` may write one `undefined`.
- **Rule S, one method for several kinds of argument.** A method generic over a sealed trait
  (`Site`, `Point`, `Direction`, `DirectVector`, `ReciprocalVector`) or over `T: Real` is one
  method with overloads: in the Python stubs `@overload` per kind of argument, in the
  declarations one signature per kind, each with the result type of its kind
  (`site_symmetry(x: Uvw) -> SiteSymmetry[Uvw, PointOp]`); where the result type is the same for
  every kind, one signature with the union (`LatticeBasis::direction`). The sealed trait is a union
  type alias of the argument types; `Point` names points only, as `GUIDE.md` §5 names them. Where
  the crate has a `_with` for one kind only (a point in floating point), the tolerance is accepted
  with that kind only; with another kind it is a `TypeError`.
- **Rule C, conversions and constructors.** `From<A> for B` and `TryFrom<A> for B` are, in Python,
  the constructor of `B` taking an `A`; in TypeScript `B.from(a)`, or nothing where the union of
  `A` is part of that of `B`. A conversion that the crate also names (a method, a variant) has
  that name as its only counterpart. Every constructor of a class is `new X(…)` in TypeScript,
  only the keys have `X.of(symbol)` (their instances are singletons); a union of rule E has no
  constructor, and the crate's `new` of such a type is the namespace function `from`.
- **Rule T, traits.** The standard traits map as follows; the note of each type lists those it
  has.

  | Trait | Python | TypeScript |
  | --- | --- | --- |
  | `Display` | `str(x)` | `x.toString()`; no class: `X.format(x)` |
  | `FromStr` | `X(text)`, with `dimension` where the text does not give it; `X.parse(text)` where the constructor takes the parts (`SymOp`, with the options of its kind, decision 4) | `X.parse(text)`, with `dimension` where the text does not give it and with the options of its kind for `SymOp` (decision 4); keys `X.of(symbol)`; no class: `X.parse(text)` |
  | `Error` | an exception class | `SymcrysError` |
  | `Eq`, `PartialEq` | `==` | `equals(other)` of a class; keys also `===`; no class: none |
  | `Hash` | `hash(x)` | — (no protocol) |
  | `Ord` | `<`, `<=`, `>`, `>=` | `X.compare(a, b)` |
  | `Default` | `X.default()`, with `dimension` where the type does not give it, or `identity(…)` where the type has one | `X.default()`, with `dimension` where the type does not give it, or `identity(…)` |
  | `Neg` | `-x` | `x.negate()`; no class: `X.negate(x)` |

  "No class" is a type of TypeScript that is no class (a union of rule E or D, an interface of
  rule R): its counterparts are functions of the namespace of its name (rule E), and a string of
  rule E compares by `===`. A Python class has `__str__`, `__eq__`, `__hash__`, the order and
  `__neg__` of its own only where its type has the trait. A sealed trait of the crate that bounds
  the keys or the arguments of methods is a union type alias of its implementors in the stubs and
  declarations; its items are members of each implementor.
- **Rule X, errors.** Errors are those of the language (decision 17). A value of the wrong type is
  a `TypeError`; one of the wrong shape, length or dimension (a length that does not fit the
  receiver, a method the crate has for another `N` only) a `ValueError` in Python and a
  `RangeError` in TypeScript, with the binding's text. A value the crate refuses, or that the
  binding refuses as an overflow (rule N), is an error of the crate's variant: in Python
  `<Variant>Error`, a subclass of `SymcrysError`, itself a subclass of `ValueError`, holding the
  variant's fields as attributes (`OverflowError` also a subclass of Python's own); in TypeScript
  a `SymcrysError`, a subclass of `RangeError`, with `kind` the name of the variant and `data` a
  readonly object of its fields, typed as a union told apart by the error's `kind`
  (decision 15). Every variant names the operation, the function as the caller called it in the
  case of its language (`CrystalClass.setting_with`, `CrystalClass.settingWith`; the class for a
  constructor), in its first field `operation`, and the message, the crate's `Display`, begins
  with it: the binding rebuilds the variant with that name in `operation` and uses the crate's
  `Display`. Where the remedy of a refusal of the
  crate lies in the binding's own API, an option or an argument by which the binding chooses
  what the crate chooses by a type (the kind of `SymOp.parse`, the dimension of
  `parse(text, dimension)`, the family of `Setting.parse`), the binding asks the crate whether it
  reads the input with another value of it and, where it does, writes after the crate's text,
  which it does not change, `; symcrys reads it <as what>: pass <what>`, the values written as
  the caller writes them in its language (`; symcrys reads it as a point operation of a
  magnetic group: pass { magnetic: true }`, Python `pass magnetic=True`; `; symcrys reads it as
  an affine operation without time reversal: pass { affine: true }`, Python `pass affine=True`;
  `; symcrys reads it in
  the dimension 1 or 2: pass one of them as the dimension`); kind and data stay the crate's. One
  function of each binding appends the sentence, and every such sentence passes through it. A
  sentence states how the crate reads the input, also against an option the caller gave
  (`SymOp.parse('x,y,z', { magnetic: true })`: `…; symcrys reads it as a point operation
  without time reversal: pass { magnetic: false }`), after the crate's own description of the text
  it expects. The cases are: the kind of `SymOp.parse` (`affine`, `magnetic`); the dimension of
  `parse(text, dimension)` of `Hkl`, `Uvw`, `SymbolicIndex`, `SymbolicIndices`, `SymbolicDirection`, `Inequality` and
  `OperationDescription`; the family of `Setting.parse` and `Setting.fromJSON`, and of the key
  and the setting that `Identified.fromJSON`, `AffineIdentified.fromJSON` and
  `CartesianIdentified.fromJSON` read in the family their caller names. The others have none:
  `SymOp.identity` is refused only at the boundary; a key read by its own class
  (`CrystalClass.of`, `CrystalClass.fromJSON`) has its family in its class, as in the crate, no
  argument; a refusal of a tolerance names the option
  `tolerance` in the crate's text already, and one of a fraction (`CoordinateChange.read`,
  `SymOp.read`) the fractions, the package's `Rational`; `Coordinates.parse`, `Hkil.parse` and
  `Uvtw.parse` take no dimension; exact and floating-point input is told by its type, of which no refusal has a
  remedy. In
  Python `OverflowError` is no name of
  `__all__`, so that `from symcrys import *` does not hide Python's own (`symcrys.OverflowError`
  names it); no name of `__all__` is that of a builtin.

## Errors

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `Error` | `class SymcrysError(ValueError)` | `class SymcrysError extends RangeError` | A value the crate refuses: one subclass `<Variant>Error` per variant in Python; in TypeScript `kind` is the variant and `data` a readonly object of its fields, narrowed by `kind` (decision 15). Every variant holds `operation`, the function as the caller called it, with which the message, the crate's `Display`, begins (rule X). Traits: Display, Error, PartialEq (Python, TypeScript: no PartialEq — an exception compares by identity; a caller compares its variant and fields). |
| `Error::operation` | `operation: str` | `readonly data: { readonly operation: string }` | The operation every variant names, the function as the caller called it (rule X): an attribute of the base class in Python, as it is one of each class of a variant, beside which a method of the same name cannot stand; in TypeScript the field of `data` that every kind has. |
| `Error::with_operation` | — | — | **Excluded:** a binding gives each error of the crate the name of the function as its caller called it at its boundary (rule X); a caller of a binding makes no error of the crate. |
| `Error::Overflow` | `class OverflowError(SymcrysError, builtins.OverflowError): operation: str` | `kind: 'Overflow', data: { operation: string }` | Rule X; also an integer beyond the range of `i64`, in TypeScript one beyond ±(2⁵³ − 1), and a `Fraction` with a part of 2⁶³ or more where a `Fraction` is taken, refused by the binding (rule N). |
| `Error::Singular` | `class SingularError(SymcrysError): operation: str` | `kind: 'Singular', data: { operation: string }` | Rule X. |
| `Error::NotFinite` | `class NotFiniteError(SymcrysError): operation: str` | `kind: 'NotFinite', data: { operation: string }` | Rule X. |
| `Error::OutOfRange` | `class OutOfRangeError(SymcrysError): operation: str` | `kind: 'OutOfRange', data: { operation: string }` | Rule X. |
| `Error::ZeroVector` | `class ZeroVectorError(SymcrysError): operation: str` | `kind: 'ZeroVector', data: { operation: string }` | Rule X. |
| `Error::InvalidInput` | `class InvalidInputError(SymcrysError): operation: str, reason: str` | `kind: 'InvalidInput', data: { operation: string; reason: string }` | Rule X. |
| `Error::NotUnimodular` | `class NotUnimodularError(SymcrysError): operation: str, determinant: str` | `kind: 'NotUnimodular', data: { operation: string; determinant: string }` | Rule X. |
| `Error::NotRational` | `class NotRationalError(SymcrysError): operation: str, entry: float, tolerance: float, largest_denominator: int` | `kind: 'NotRational', data: { operation: string; entry: number; tolerance: number; largestDenominator: number }` | Rule X. |
| `Error::NotInteger` | `class NotIntegerError(SymcrysError): operation: str, row: int, column: int, entry: Fraction` | `kind: 'NotInteger', data: { operation: string; row: number; column: number; entry: Rational }` | Rule X. |
| `Error::NotChangeOfBasis` | `class NotChangeOfBasisError(SymcrysError): operation: str` | `kind: 'NotChangeOfBasis', data: { operation: string }` | Rule X. |
| `Error::NotWrittenFraction` | `class NotWrittenFractionError(SymcrysError): operation: str, component: int, value: float` | `kind: 'NotWrittenFraction', data: { operation: string; component: number; value: number }` | Rule X. |
| `Error::NotWrittenTranslation` | `class NotWrittenTranslationError(SymcrysError): operation: str, component: int, value: float` | `kind: 'NotWrittenTranslation', data: { operation: string; component: number; value: number }` | Rule X. |
| `Error::InvalidTolerance` | `class InvalidToleranceError(SymcrysError): operation: str, value: float, kind: str, bound: float` | `kind: 'InvalidTolerance', data: { operation: string; value: number; kind: 'operations' \| 'directions' \| 'points' \| 'metric tensors' \| 'components of tensors'; bound: number }` | Rule X; `kind` the crate's text of the kind of tolerance, a union of literals in TypeScript. |
| `Error::DivisionByZero` | `class DivisionByZeroError(SymcrysError): operation: str` | `kind: 'DivisionByZero', data: { operation: string }` | Rule X; a denominator of 0 in a text, in Python also of a subclass of `Fraction` that reads 0 (`Fraction` itself raises `ZeroDivisionError`). |
| `Error::Parse` | `class ParseError(SymcrysError): operation: str, input: str, expected: str` | `kind: 'Parse', data: { operation: string; input: string; expected: string }` | Rule X. |
| `Error::NotGroup` | `class NotGroupError(SymcrysError): operation: str, group_defect: GroupDefect` | `kind: 'NotGroup', data: { operation: string; groupDefect: GroupDefect }` | Rule X. |
| `Error::OrderExceeded` | `class OrderExceededError(SymcrysError): operation: str, bound: int` | `kind: 'OrderExceeded', data: { operation: string; bound: number }` | Rule X. |
| `Error::MetricNotKept` | `class MetricNotKeptError(SymcrysError): operation: str, index: int, deviation: float` | `kind: 'MetricNotKept', data: { operation: string; index: number; deviation: number }` | Rule X. |
| `Error::SymmetryElementsExceeded` | `class SymmetryElementsExceededError(SymcrysError): operation: str, count: int, bound: int` | `kind: 'SymmetryElementsExceeded', data: { operation: string; count: number; bound: number }` | Rule X; `count` saturates at `LARGEST_EXACT_COUNT`, 2⁵³ − 1 (decision 14). |
| `Error::Ambiguous` | `class AmbiguousError(SymcrysError): operation: str, input: str, candidates: list[str]` | `kind: 'Ambiguous', data: { operation: string; input: string; candidates: string[] }` | Rule X. |
| `Error::UnknownSetting` | `class UnknownSettingError(SymcrysError): operation: str, number: int, count: int` | `kind: 'UnknownSetting', data: { operation: string; number: number; count: number }` | Rule X. |
| `Error::NotOrthogonal` | `class NotOrthogonalError(SymcrysError): operation: str, index: int, deviation: float` | `kind: 'NotOrthogonal', data: { operation: string; index: number; deviation: number }` | Rule X. |
| `Error::NotCrystallographic` | `class NotCrystallographicError(SymcrysError): operation: str, index: int, deviation: float` | `kind: 'NotCrystallographic', data: { operation: string; index: number; deviation: number }` | Rule X. |
| `Error::NotCrystallographicOrder` | `class NotCrystallographicOrderError(SymcrysError): operation: str, index: int \| None, deviation: float` | `kind: 'NotCrystallographicOrder', data: { operation: string; index: number \| undefined; deviation: number }` | Rule X. |
| `Error::NoGroupWithin` | `class NoGroupWithinError(SymcrysError): operation: str, tolerance_defect: ToleranceDefect` | `kind: 'NoGroupWithin', data: { operation: string; toleranceDefect: ToleranceDefect }` | Rule X. |
| `Error::ToleranceBelowDeviation` | `class ToleranceBelowDeviationError(SymcrysError): operation: str, tolerance: float, operator_deviation: float` | `kind: 'ToleranceBelowDeviation', data: { operation: string; tolerance: number; operatorDeviation: number }` | Rule X. |
| `Error::NotConventional` | `class NotConventionalError(SymcrysError): operation: str, conventional_defect: ConventionalDefect` | `kind: 'NotConventional', data: { operation: string; conventionalDefect: ConventionalDefect }` | Rule X. |
| `Error::NotClosed` | `class NotClosedError(SymcrysError): operation: str, left: int, right: int, product: int, deviation: float` | `kind: 'NotClosed', data: { operation: string; left: number; right: number; product: number; deviation: number }` | Rule X. |
| `Error::FormUnresolved` | `class FormUnresolvedError(SymcrysError): operation: str, dimension: int, pivots: int` | `kind: 'FormUnresolved', data: { operation: string; dimension: number; pivots: number }` | Rule X. |
| `Error::NotIntrinsicallySymmetric` | `class NotIntrinsicallySymmetricError(SymcrysError): operation: str, component: int, partner: int, deviation: float` | `kind: 'NotIntrinsicallySymmetric', data: { operation: string; component: number; partner: number; deviation: number }` | Rule X. |
| `Result` | — | — | **Excluded:** an `Err` is raised or thrown; `Result<T>` is `T`. |
| `GroupDefect` | `class GroupDefect` | `type GroupDefect = { kind: … } \| …` | Data enum (rule D). Traits: Display, Eq. |
| `GroupDefect::IdentityMissing` | `GroupDefect.IdentityMissing()` | `{ kind: 'IdentityMissing' }` | A variant (rule D). |
| `GroupDefect::Duplicate` | `GroupDefect.Duplicate(first: int, second: int)` | `{ kind: 'Duplicate'; first: number; second: number }` | A variant (rule D). |
| `GroupDefect::ProductMissing` | `GroupDefect.ProductMissing(left: int, right: int)` | `{ kind: 'ProductMissing'; left: number; right: number }` | A variant (rule D). |
| `ToleranceDefect` | `class ToleranceDefect` | `type ToleranceDefect = { kind: … } \| …` | Data enum (rule D). Traits: Display, PartialEq. |
| `ToleranceDefect::NearCopies` | `ToleranceDefect.NearCopies(first: int, second: int)` | `{ kind: 'NearCopies'; first: number; second: number }` | A variant (rule D). |
| `ToleranceDefect::Unsettled` | `ToleranceDefect.Unsettled()` | `{ kind: 'Unsettled' }` | A variant (rule D). |
| `ToleranceDefect::Residual` | `ToleranceDefect.Residual(orthogonality: float, closure: float)` | `{ kind: 'Residual'; orthogonality: number; closure: number }` | A variant (rule D). |
| `ToleranceDefect::FarFrom` | `ToleranceDefect.FarFrom(index: int, deviation: float)` | `{ kind: 'FarFrom'; index: number; deviation: number }` | A variant (rule D). |
| `ConventionalDefect` | `class ConventionalDefect` | `type ConventionalDefect = { kind: … } \| …` | Data enum (rule D). Traits: Display, Eq. |
| `ConventionalDefect::Translation` | `ConventionalDefect.Translation(index: int)` | `{ kind: 'Translation'; index: number }` | A variant (rule D). |
| `ConventionalDefect::LinearParts` | `ConventionalDefect.LinearParts()` | `{ kind: 'LinearParts' }` | A variant (rule D). |

## Numbers

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `Rational` | `fractions.Fraction` | `class Rational` | **Native:** Python: the native `Fraction` (lowest terms, positive denominator, as the crate's), its members `Fraction`'s own as their rows name them; where a `Fraction` is taken, an input `Fraction` whose numerator or denominator has a magnitude of 2⁶³ or more is `OverflowError`, and one whose numerator or denominator is no `int` a `TypeError` (rule N). TypeScript: an immutable value class with the members of its rows; arithmetic is not carried over (decision 7). Traits: Display, FromStr, Eq, Hash, Ord, Default, Neg (TypeScript: no Default, Neg — the arithmetic of the crate is not carried over, decision 7). |
| `Rational::ZERO` | `Fraction(0)` | `static readonly ZERO: Rational` | TypeScript: a static getter, which gives the crate's constant at each read (decision 7). |
| `Rational::ONE` | `Fraction(1)` | `static readonly ONE: Rational` | TypeScript: a static getter, which gives the crate's constant at each read (decision 7). |
| `Rational::new` | `Fraction(num, den)` | `new Rational(num: number, den: number)` | The crate reduces. TypeScript: a non-integer `number` or `NaN` is a `TypeError` (rule N). |
| `Rational::from_f64` | `Fraction(x: float)` | `static fromNumber(x: number): Rational` | Python's own conversion is exact as the crate's. TypeScript: most results have a denominator beyond 2⁵³ (0.1 is 3602879701896397/2⁵⁵) and are refused as `Overflow` (decision 7). |
| `Rational::numer` | `numerator: int` | `readonly numerator: number` | A field in both languages. |
| `Rational::denom` | `denominator: int` | `readonly denominator: number` | A field in both languages. |
| `Rational::is_integer` | `x.denominator == 1` | `isInteger(): boolean` | Python 3.10 has no `Fraction.is_integer`. |
| `Rational::is_zero` | `x == 0` | `isZero(): boolean` |  |
| `Rational::abs` | `abs(x)` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::signum` | — | — | **Excluded:** arithmetic; Python has `x > 0`, `x < 0`. |
| `Rational::floor` | `math.floor(x)` | `floor(): number` |  |
| `Rational::ceil` | `math.ceil(x)` | `ceil(): number` |  |
| `Rational::fract` | — | — | **Excluded:** arithmetic (`x - math.floor(x)` in Python). |
| `Rational::recip` | `1 / x` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::checked_add` | `x + y` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::checked_sub` | `x - y` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::checked_mul` | `x * y` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::checked_div` | `x / y` | — | **Excluded:** TypeScript: arithmetic (decision 7). |
| `Rational::to_f64` | `float(x)` | `toNumber(): number` | Python's own conversion rounds correctly as the crate's. |
| `impl Neg for Rational` | `-x` | — | **Excluded:** TypeScript: arithmetic is not carried over (decision 7); in Python the negation of `Fraction` (rule T). |
| `impl From<i8> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl From<i16> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl From<i32> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl From<u8> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl From<u16> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl From<u32> for Rational` | `Fraction(n: int)` | `Rational.from(n)` | **Native:** Python: the constructor of `Fraction`. As `TryFrom<i64>`: the integer as a rational; one name for both (rule C). |
| `impl TryFrom<i64> for Rational` | `Fraction(n: int)` | `static from(n: number): Rational` | **Native:** Python: the constructor of `Fraction`. TypeScript: rule C; also the counterpart of the conversions `From` of the smaller integers. |
| `Matrix` | `IntArray \| FloatArray \| FractionArray (2-D)` | `number[][] \| Rational[][]` | **Array:** a matrix is an array (rule N); its arithmetic is NumPy's or the caller's. |
| `impl From<[[T; N]; N]> for Matrix` | `IntArrayLike \| FloatArrayLike \| FractionArrayLike` | `number[][] \| Rational[][]` | **Array:** an array-like of the shape is accepted where the crate takes a matrix (rule N). |
| `impl From<Matrix> for [[T; N]; N]` | `IntArray \| FloatArray \| FractionArray` | `number[][] \| Rational[][]` | **Array:** a matrix of a result is an array (rule N). |
| `Vector` | `IntArray \| FloatArray \| FractionArray (1-D)` | `number[] \| Rational[]` | **Array:** a vector is an array (rule N); its arithmetic is NumPy's or the caller's. |
| `impl From<[T; N]> for Vector` | `IntArrayLike \| FloatArrayLike \| FractionArrayLike` | `number[] \| Rational[]` | **Array:** an array-like of the shape is accepted where the crate takes a vector (rule N). |
| `impl From<Vector> for [T; N]` | `IntArray \| FloatArray \| FractionArray` | `number[] \| Rational[]` | **Array:** a vector of a result is an array (rule N). |
| `Scalar` | — | — | **Excluded:** a bound of the generic arithmetic; the entries of an array are `int`, `float` or `Fraction` (`number`, `Rational`). |
| `Real` | — | — | **Excluded:** a bound of methods that take exact or floating-point input; in a binding the type of the entries decides (rule N). |

## Tolerances

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `tolerances` | `module symcrys.tolerances` | `const tolerances` | A module in Python and in TypeScript a frozen object, read from the crate when the package is initialised (decisions 1 and 13): the bounds a caller meets, the constants below and the bounds of the kinds of tolerance (decision 13). |
| `tolerances::CALLER_GROUP_ORDER` | `tolerances.CALLER_GROUP_ORDER` | `tolerances.CALLER_GROUP_ORDER` |  |
| `tolerances::CRYSTAL_CLASS_ORDER` | `tolerances.CRYSTAL_CLASS_ORDER` | `tolerances.CRYSTAL_CLASS_ORDER` |  |
| `tolerances::WRITTEN_FRACTION_DENOMINATOR` | `tolerances.WRITTEN_FRACTION_DENOMINATOR` | `tolerances.WRITTEN_FRACTION_DENOMINATOR` |  |
| `tolerances::WRITTEN_FRACTION_EPSILON` | `tolerances.WRITTEN_FRACTION_EPSILON` | `tolerances.WRITTEN_FRACTION_EPSILON` |  |
| `tolerances::WRITTEN_TRANSLATION_DENOMINATOR` | `tolerances.WRITTEN_TRANSLATION_DENOMINATOR` | `tolerances.WRITTEN_TRANSLATION_DENOMINATOR` |  |
| `tolerances::WRITTEN_TRANSLATION_PLACES` | `tolerances.WRITTEN_TRANSLATION_PLACES` | `tolerances.WRITTEN_TRANSLATION_PLACES` |  |
| `tolerances::EXACT_GROUP_MATCH` | `tolerances.EXACT_GROUP_MATCH` | `tolerances.EXACT_GROUP_MATCH` |  |
| `tolerances::FLAT_CELL_RATIO` | `tolerances.FLAT_CELL_RATIO` | `tolerances.FLAT_CELL_RATIO` |  |
| `tolerances::HALF_LEAST_DISTANCE` | `tolerances.HALF_LEAST_DISTANCE` | `tolerances.HALF_LEAST_DISTANCE` |  |
| `tolerances::EXACT_GROUP_PASSES` | `tolerances.EXACT_GROUP_PASSES` | `tolerances.EXACT_GROUP_PASSES` |  |
| `tolerances::EXACT_GROUP_RESIDUAL` | `tolerances.EXACT_GROUP_RESIDUAL` | `tolerances.EXACT_GROUP_RESIDUAL` |  |
| `tolerances::LARGEST_EXACT_COUNT` | `tolerances.LARGEST_EXACT_COUNT` | `tolerances.LARGEST_EXACT_COUNT` |  |
| `tolerances::LINE_POINT_GROUP_ORDER` | `tolerances.LINE_POINT_GROUP_ORDER` | `tolerances.LINE_POINT_GROUP_ORDER` |  |
| `tolerances::MAGNETIC_POINT_GROUP_ORDER` | `tolerances.MAGNETIC_POINT_GROUP_ORDER` | `tolerances.MAGNETIC_POINT_GROUP_ORDER` |  |
| `tolerances::NEAR_COPIES_FACTOR` | `tolerances.NEAR_COPIES_FACTOR` | `tolerances.NEAR_COPIES_FACTOR` |  |
| `tolerances::PLANE_POINT_GROUP_ORDER` | `tolerances.PLANE_POINT_GROUP_ORDER` | `tolerances.PLANE_POINT_GROUP_ORDER` |  |
| `tolerances::SYMMETRY_ELEMENT_COUNT` | `tolerances.SYMMETRY_ELEMENT_COUNT` | `tolerances.SYMMETRY_ELEMENT_COUNT` |  |
| `Tolerance` | `float` | `number` | **Folded:** a number parameter `tolerance` (rule O), validated by the crate. |
| `impl TryFrom<f64> for Tolerance` | `tolerance: float` | `tolerance: number` | **Folded:** into the number parameter `tolerance`, which the crate validates (rule O). |
| `ToleranceKind` | `module symcrys.tolerances` | `const tolerances` | A sealed trait: the kinds are no types of a binding (their rows); its counterpart is the module that holds the bound of each kind as a constant (decision 13). |
| `ToleranceKind::BOUND` | `tolerances.OPERATIONS_TOLERANCE_BOUND, tolerances.DIRECTIONS_TOLERANCE_BOUND, tolerances.POINTS_TOLERANCE_BOUND, tolerances.METRIC_TENSORS_TOLERANCE_BOUND, tolerances.COMPONENTS_TOLERANCE_BOUND: float` | `tolerances.OPERATIONS_TOLERANCE_BOUND, tolerances.DIRECTIONS_TOLERANCE_BOUND, tolerances.POINTS_TOLERANCE_BOUND, tolerances.METRIC_TENSORS_TOLERANCE_BOUND, tolerances.COMPONENTS_TOLERANCE_BOUND: number` | Constants of `tolerances`, one per kind of tolerance (decision 13). |
| `ToleranceKind::NAME` | — | — | **Excluded:** the name of a kind of tolerance, which the error carries (`InvalidToleranceError.kind`). |
| `Operations` | — | — | **Excluded:** the kind of a tolerance is given by the parameter that takes it. |
| `Directions` | — | — | **Excluded:** the kind of a tolerance is given by the parameter that takes it. |
| `Points` | — | — | **Excluded:** the kind of a tolerance is given by the parameter that takes it. |
| `MetricTensors` | — | — | **Excluded:** the kind of a tolerance is given by the parameter that takes it. |
| `Components` | — | — | **Excluded:** the kind of a tolerance is given by the parameter that takes it. |
| `EPSILON` | `EPSILON: float` | `EPSILON: number` | The default of every `tolerance`. |

## Operations

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `SymOp` | `class SymOp(Generic[T, W])` | `class SymOp<T, W>` | One generic type (rule G): `T` the time reversal, `None` (`undefined`) or `bool`; `W` the translation part, `None` (`undefined`) for a point operation or `FractionArray` (`Rational[]`) (decision 4). A value class. Text form (`x,-y,z+1/2`; with the moment of an operation of a magnetic group, `-x,y,-z [u,-v,w]`): `str(op)` and the static `SymOp.parse(text: str, *, affine: bool = False, magnetic: bool = False) -> SymOp`, not the constructor, whose `translation` is the translation part itself; TypeScript `toString()` and `SymOp.parse(text: string, options?: { affine?: boolean; magnetic?: boolean }): SymOp`. The text gives `N`, the options the kind, as in `SymOp.identity`: `affine` an array as `W`, `magnetic` `T` = `bool`, absent `None` (`undefined`); a text of another kind is refused (decision 4). Traits: Display, FromStr, Eq, Hash, Default. |
| `SymOp::describe` | `describe(self: AffineOp) -> AffineOperationDescription` | `describe(this: AffineOp): AffineOperationDescription` | Of an `AffineOp` without time reversal (the impl block `SymOp<N, NonMagnetic, Vector<Rational, N>>`). |
| `SymOp::new` | `SymOp(linear: IntArrayLike, translation: None = None, *, time_reversal: None = None) -> SymOp[None, None]; SymOp(linear: IntArrayLike, translation: None = None, *, time_reversal: bool) -> SymOp[bool, None]; SymOp(linear: IntArrayLike, translation: None = None, *, time_reversal: bool \| None) -> SymOp[bool \| None, None]; SymOp(linear: IntArrayLike, translation: FractionArrayLike, *, time_reversal: None = None) -> SymOp[None, FractionArray]; SymOp(linear: IntArrayLike, translation: FractionArrayLike, *, time_reversal: bool) -> SymOp[bool, FractionArray]; SymOp(linear: IntArrayLike, translation: FractionArrayLike, *, time_reversal: bool \| None) -> SymOp[bool \| None, FractionArray]` | `new SymOp(linear: number[][], translation: W, options: { timeReversal: T }): SymOp<T, W>; new SymOp(linear: number[][]): SymOp<undefined, undefined>; new SymOp(linear: number[][], translation: W, options?: { timeReversal?: undefined }): SymOp<undefined, W>; new SymOp(linear: number[][], translation: W, options: { timeReversal?: T } \| undefined): SymOp<T \| undefined, W>; new SymOp<boolean \| undefined, W>(linear: number[][], translation: W, options: { timeReversal?: boolean } \| undefined): SymOp<boolean \| undefined, W>` | `translation` absent: a point operation, `W` = `None` (`undefined`); `time_reversal` absent: `NonMagnetic`, `T` = `None` (`undefined`); present: `Magnetic`, `T` the type of the value given, `bool`, or `bool \| None` of a value of that type or of an options value whose time reversal is optional (decision 4). TypeScript: a signature by which a part may be absent refuses a kind that has the part, stated by a type argument or by the type of the variable, as a constructor cannot type its result otherwise; the one for options that may be absent types them as the union of `{ timeReversal: T }`, `{ timeReversal?: T \| undefined }` and `undefined`, so that TypeScript keeps the `undefined` (rule G); the last takes options from which TypeScript infers no `undefined`, such as `flag ? { timeReversal: true } : {}` in the call or, under `exactOptionalPropertyTypes`, options declared `{ timeReversal?: boolean }`, where the caller states the kind. Python: the signatures of each kind of translation, absent or given, so that `W` is `None` or a `FractionArray`, whatever array-like the caller passes (rule G). |
| `SymOp::read` | `static read(linear: IntArrayLike, translation: FloatArrayLike, *, time_reversal: None = None) -> SymOp[None, FractionArray]; static read(linear: IntArrayLike, translation: FloatArrayLike, *, time_reversal: bool) -> SymOp[bool, FractionArray]; static read(linear: IntArrayLike, translation: FloatArrayLike, *, time_reversal: bool \| None) -> SymOp[bool \| None, FractionArray]` | `static read(linear: number[][], translation: number[], options: { timeReversal: boolean }): AffineOp<boolean>; static read(linear: number[][], translation: number[], options?: { timeReversal?: undefined }): AffineOp; static read(linear: number[][], translation: number[], options?: { timeReversal?: boolean }): AffineOp<boolean \| undefined>` | The impl block `AffineOp<N, T>`. A function of its own, as `CoordinateChange::read`: the constructor takes exact numbers, this one a translation part in floating point (rule N); the time reversal as in the constructor (decision 4). |
| `SymOp::identity` | `static identity(dimension: int, *, affine: Literal[False] = False, magnetic: Literal[False] = False) -> SymOp[None, None]; static identity(dimension: int, *, affine: Literal[False] = False, magnetic: Literal[True]) -> SymOp[bool, None]; static identity(dimension: int, *, affine: Literal[True], magnetic: Literal[False] = False) -> SymOp[None, FractionArray]; static identity(dimension: int, *, affine: Literal[True], magnetic: Literal[True]) -> SymOp[bool, FractionArray]; static identity(dimension: int, *, affine: bool = False, magnetic: bool = False) -> SymOp[bool \| None, FractionArray \| None]` | `static identity(dimension: number, options: { affine: true; magnetic: true }): AffineOp<boolean>; static identity(dimension: number, options: { affine: true; magnetic?: false }): AffineOp; static identity(dimension: number, options: { affine: true; magnetic?: boolean }): AffineOp<boolean \| undefined>; static identity(dimension: number, options: { affine?: false; magnetic: true }): PointOp<boolean>; static identity(dimension: number, options?: { affine?: false; magnetic?: false }): PointOp; static identity(dimension: number, options: { affine?: false; magnetic?: boolean }): PointOp<boolean \| undefined>; static identity(dimension: number, options: { affine?: boolean; magnetic: true }): SymOp<boolean, Rational[] \| undefined>; static identity(dimension: number, options: { affine?: boolean; magnetic?: false }): SymOp<undefined, Rational[] \| undefined>; static identity(dimension: number, options?: { affine?: boolean; magnetic?: boolean }): SymOp<boolean \| undefined, Rational[] \| undefined>` | `dimension`: N is not given by input (decision 2). `affine` gives the affine identity, `magnetic` that of a magnetic group, which does not reverse time, as the crate's `identity()` of each type; overloads type the result (`PointOp`, `AffineOp`, `PointOp[bool]`, …; decision 4). |
| `SymOp::linear_part` | `linear_part() -> IntArray` | `linearPart(): number[][]` |  |
| `SymOp::translation_part` | `translation_part() -> W` | `translationPart(): W` |  |
| `SymOp::time_reversal` | `time_reversal() -> T` | `timeReversal(): T` | `None` (`undefined`) for an operation without time-reversal part, else `bool` (decision 4). |
| `SymOp::has_time_reversal` | `has_time_reversal() -> bool` | `hasTimeReversal(): boolean` |  |
| `SymOp::compose` | `compose(other: SymOp) -> SymOp` | `compose(other: SymOp): SymOp` |  |
| `SymOp::inverse` | `inverse() -> SymOp` | `inverse(): SymOp` |  |
| `SymOp::point` | `point(x: FractionArrayLike) -> FractionArray; point(x: FloatArrayLike) -> FloatArray` | `point(x: Rational[]): Rational[]; point(x: number[]): number[]` | Overloads: exact or floating point by the type of the entries (rule N). |
| `SymOp::direction` | `direction(uvw: Uvw) -> Uvw` | `direction(uvw: Uvw): Uvw` |  |
| `SymOp::face` | `face(hkl: Hkl) -> Hkl` | `face(hkl: Hkl): Hkl` |  |
| `SymOp::transformed` | `transformed(change: CoordinateChange) -> SymOp` | `transformed(change: CoordinateChange): SymOp` | Several impl blocks: `PointOp<N, T>`, `AffineOp<N, T>`; one method. |
| `PointOp` | `PointOp = SymOp[T, None]` | `type PointOp<T = undefined> = SymOp<T, undefined>` | A type alias, as in the crate; `T` defaults to `None` (rule G). |
| `AffineOp` | `AffineOp = SymOp[T, FractionArray]` | `type AffineOp<T = undefined> = SymOp<T, Rational[]>` | A type alias, as in the crate; `T` defaults to `None` (rule G). |
| `TimeReversal` | — | — | **Excluded:** the time-reversal part is `None` or a `bool` (decision 4). |
| `Magnetic` | `bool` | `boolean` | **Native:** the time-reversal part of a magnetic operation is a `bool` (decision 4). |
| `NonMagnetic` | `None` | `undefined` | **Native:** the time-reversal part of an operation without it is `None` (decision 4). |
| `TranslationPart` | — | — | **Excluded:** the translation part is `None` or an array (`SymOp`, decision 4). |

## Keys and settings

The methods of `Setting<K>` exist for some families only, by bounds on private traits of the crate;
the note of each row names the families, found by compiling every method for every family.

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `CatalogueKey` | `CatalogueKey = CrystalClass \| MagneticPointGroup \| …` | `type CatalogueKey = CrystalClass \| MagneticPointGroup \| …` | A union type alias of the key types in the stubs and declarations (rule T); its items are members of each key type. |
| `CatalogueKey::ALL` | `list(K)` | `static readonly ALL: K[]` | **Native:** Python: the iteration of the enum, in the order of the family. |
| `CatalogueKey::ordinal` | `ordinal() -> int` | `ordinal(): number` | A method of each key type. |
| `PointGroupKey` | `PointGroupKey = CrystalClass \| MagneticPointGroup \| PlanePointGroup \| LinePointGroup` | `type PointGroupKey = CrystalClass \| MagneticPointGroup \| PlanePointGroup \| LinePointGroup` | A union type alias (rule T). |
| `AffineGroupKey` | `AffineGroupKey = PlaneGroup \| FriezeGroup \| LineGroup` | `type AffineGroupKey = PlaneGroup \| FriezeGroup \| LineGroup` | A union type alias (rule T). |
| `MagneticGroupKey` | `MagneticGroupKey = MagneticPointGroup` | `type MagneticGroupKey = MagneticPointGroup` | A union type alias (rule T). |
| `Setting` | `class Setting(Generic[K])` | `class Setting<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>` | One generic type (rule G), `K` covariant and bound to the keys of the families with settings, `CatalogueKey` but the key `BlackWhitePointGroup` of a subset without settings (decision 23), in TypeScript `Exclude<CatalogueKey, BlackWhitePointGroup>` written out (decision 24); a value of key and number, compared with `==` (`equals()`), not one instance per setting (decision 11). A method that the crate gives only some families is typed on its receiver (`self`, `this`) for them, with overloads where the result type depends on the family (decision 3). Text form: `str(s)`, `Setting(K, text)`; TypeScript `toString()`, `Setting.parse(K, text)` (decision 6). Traits: Display, FromStr, Eq, Hash. |
| `Setting::asymmetric_unit` | `asymmetric_unit(self: Setting[AffineGroupKey]) -> AsymmetricUnit` | `asymmetricUnit(this: Setting<AffineGroupKey>): AsymmetricUnit` | PG, FG, LG. |
| `Setting::describe_operations` | `describe_operations(self: Setting[PointGroupKey]) -> list[OperationDescription]; describe_operations(self: Setting[AffineGroupKey]) -> list[AffineOperationDescription]; describe_operations(self: Setting[PointGroupKey \| AffineGroupKey]) -> list[OperationDescription] \| list[AffineOperationDescription]` | `describeOperations(this: Setting<PointGroupKey>): OperationDescription[]; describeOperations(this: Setting<AffineGroupKey>): AffineOperationDescription[]; describeOperations(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): OperationDescription[] \| AffineOperationDescription[]` | All families; overloads per family, and one for a setting whose family the type does not tell (decision 3). |
| `Setting::symbol_positions` | `symbol_positions(self: Setting[PointGroupKey]) -> list[SymbolPosition]` | `symbolPositions(this: Setting<PointGroupKey>): SymbolPosition[]` | CC, MPG, PPG, LPG. |
| `Setting::polar_axes` | `polar_axes(self: Setting[PointGroupKey]) -> list[Uvw]` | `polarAxes(this: Setting<PointGroupKey>): Uvw[]` | CC, MPG, PPG, LPG. |
| `Setting::nonpolar_directions` | `nonpolar_directions(self: Setting[PointGroupKey]) -> list[list[SymbolicDirection]]` | `nonpolarDirections(this: Setting<PointGroupKey>): SymbolicDirection[][]` | CC, MPG, PPG, LPG. |
| `Setting::wyckoff_distances` | `wyckoff_distances(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey], point: FractionArrayLike) -> list[WyckoffDistance[FractionArray]]; wyckoff_distances(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey], point: FloatArrayLike, *, lattice_basis: LatticeBasis \| None = None, tolerance: float = EPSILON) -> list[WyckoffDistance[FloatArray]]` | `wyckoffDistances(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey>, point: Rational[]): WyckoffDistance<Rational[]>[]; wyckoffDistances(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey>, point: number[], options?: { latticeBasis?: LatticeBasis; tolerance?: number }): WyckoffDistance<number[]>[]` | All families but MPG. Overloads by the kind of point; the options only with a floating-point point (rule S). |
| `Setting::wyckoff_distances_with` | `wyckoff_distances(point, *, lattice_basis, tolerance)` | `wyckoffDistances(point, { latticeBasis, tolerance })` | **Folded:** into `wyckoff_distances` (rule O). |
| `Setting::crystal_forms` | `crystal_forms(self: Setting[CrystalClass]) -> list[CrystalForm[CrystalFormType]]; crystal_forms(self: Setting[PlanePointGroup]) -> list[CrystalForm[PlaneCrystalFormType]]; crystal_forms(self: Setting[LinePointGroup]) -> list[CrystalForm[LineCrystalFormType]]; crystal_forms(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> list[CrystalForm[CrystalFormType \| PlaneCrystalFormType \| LineCrystalFormType]]` | `crystalForms(this: Setting<CrystalClass>): CrystalForm<CrystalFormType>[]; crystalForms(this: Setting<PlanePointGroup>): CrystalForm<PlaneCrystalFormType>[]; crystalForms(this: Setting<LinePointGroup>): CrystalForm<LineCrystalFormType>[]; crystalForms(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): CrystalForm<CrystalFormType \| PlaneCrystalFormType \| LineCrystalFormType>[]` | CC, PPG, LPG; overloads per family (decision 2), and one for a setting whose family the type does not tell (a key of a union, as the setting of an `Identified`). |
| `Setting::crystal_form` | `crystal_form(self: Setting[CrystalClass], face: Hkl) -> CrystalForm[CrystalFormType]; crystal_form(self: Setting[PlanePointGroup], face: Hkl) -> CrystalForm[PlaneCrystalFormType]; crystal_form(self: Setting[LinePointGroup], face: Hkl) -> CrystalForm[LineCrystalFormType]; crystal_form(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], face: Hkl) -> CrystalForm[CrystalFormType \| PlaneCrystalFormType \| LineCrystalFormType]` | `crystalForm(this: Setting<CrystalClass>, face: Hkl): CrystalForm<CrystalFormType>; crystalForm(this: Setting<PlanePointGroup>, face: Hkl): CrystalForm<PlaneCrystalFormType>; crystalForm(this: Setting<LinePointGroup>, face: Hkl): CrystalForm<LineCrystalFormType>; crystalForm(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, face: Hkl): CrystalForm<CrystalFormType \| PlaneCrystalFormType \| LineCrystalFormType>` | CC, PPG, LPG; overloads as `crystal_forms`. |
| `Setting::site_symmetry` | `site_symmetry(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], x: Uvw) -> SiteSymmetry[Uvw, PointOp]; site_symmetry(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], x: Hkl) -> SiteSymmetry[Hkl, PointOp]; site_symmetry(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], x: FractionArrayLike) -> SiteSymmetry[FractionArray, PointOp]; site_symmetry(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], x: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, PointOp]; site_symmetry(self: Setting[MagneticPointGroup], x: Uvw) -> SiteSymmetry[Uvw, PointOp[bool]]; site_symmetry(self: Setting[MagneticPointGroup], x: Hkl) -> SiteSymmetry[Hkl, PointOp[bool]]; site_symmetry(self: Setting[MagneticPointGroup], x: FractionArrayLike) -> SiteSymmetry[FractionArray, PointOp[bool]]; site_symmetry(self: Setting[MagneticPointGroup], x: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, PointOp[bool]]; site_symmetry(self: Setting[AffineGroupKey], x: FractionArrayLike) -> SiteSymmetry[FractionArray, AffineOp]; site_symmetry(self: Setting[AffineGroupKey], x: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, AffineOp]; site_symmetry(self: Setting[PointGroupKey], x: Uvw) -> SiteSymmetry[Uvw, PointOp[bool \| None]]; site_symmetry(self: Setting[PointGroupKey], x: Hkl) -> SiteSymmetry[Hkl, PointOp[bool \| None]]; site_symmetry(self: Setting[PointGroupKey \| AffineGroupKey], x: FractionArrayLike) -> SiteSymmetry[FractionArray, PointOp[bool \| None] \| AffineOp]; site_symmetry(self: Setting[PointGroupKey \| AffineGroupKey], x: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, PointOp[bool \| None] \| AffineOp]` | `siteSymmetry(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, x: Uvw): SiteSymmetry<Uvw, PointOp>; siteSymmetry(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, x: Hkl): SiteSymmetry<Hkl, PointOp>; siteSymmetry(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, x: Rational[]): SiteSymmetry<Rational[], PointOp>; siteSymmetry(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, x: number[], options?: { tolerance?: number }): SiteSymmetry<number[], PointOp>; siteSymmetry(this: Setting<MagneticPointGroup>, x: Uvw): SiteSymmetry<Uvw, PointOp<boolean>>; siteSymmetry(this: Setting<MagneticPointGroup>, x: Hkl): SiteSymmetry<Hkl, PointOp<boolean>>; siteSymmetry(this: Setting<MagneticPointGroup>, x: Rational[]): SiteSymmetry<Rational[], PointOp<boolean>>; siteSymmetry(this: Setting<MagneticPointGroup>, x: number[], options?: { tolerance?: number }): SiteSymmetry<number[], PointOp<boolean>>; siteSymmetry(this: Setting<AffineGroupKey>, x: Rational[]): SiteSymmetry<Rational[], AffineOp>; siteSymmetry(this: Setting<AffineGroupKey>, x: number[], options?: { tolerance?: number }): SiteSymmetry<number[], AffineOp>; siteSymmetry(this: Setting<PointGroupKey>, x: Uvw): SiteSymmetry<Uvw, PointOp<boolean \| undefined>>; siteSymmetry(this: Setting<PointGroupKey>, x: Hkl): SiteSymmetry<Hkl, PointOp<boolean \| undefined>>; siteSymmetry(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>, x: Rational[]): SiteSymmetry<Rational[], PointOp<boolean \| undefined> \| AffineOp>; siteSymmetry(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>, x: number[], options?: { tolerance?: number }): SiteSymmetry<number[], PointOp<boolean \| undefined> \| AffineOp>` | Overloads per family, as `operations`, and per argument (rule S): `Uvw`, `Hkl` (CC, MPG, PPG, LPG); an exact point, a floating-point point with the tolerance (all families); and for a setting whose family the type does not tell, of a direction and of a point. |
| `Setting::orbit` | `orbit(self: Setting[PointGroupKey], x: Uvw) -> list[OrbitEntry[Uvw]]; orbit(self: Setting[PointGroupKey], x: Hkl) -> list[OrbitEntry[Hkl]]; orbit(x: FractionArrayLike) -> list[OrbitEntry[FractionArray]]; orbit(x: FloatArrayLike, *, tolerance: float = EPSILON) -> list[OrbitEntry[FloatArray]]` | `orbit(this: Setting<PointGroupKey>, x: Uvw): OrbitEntry<Uvw>[]; orbit(this: Setting<PointGroupKey>, x: Hkl): OrbitEntry<Hkl>[]; orbit(x: Rational[]): OrbitEntry<Rational[]>[]; orbit(x: number[], options?: { tolerance?: number }): OrbitEntry<number[]>[]` | Overloads as `site_symmetry`. |
| `Setting::site_symmetry_with` | `site_symmetry(x, *, tolerance)` | `siteSymmetry(x, { tolerance })` | **Folded:** into `site_symmetry` (rule O). |
| `Setting::orbit_with` | `orbit(x, *, tolerance)` | `orbit(x, { tolerance })` | **Folded:** into `orbit` (rule O). |
| `Setting::wyckoff_position` | `wyckoff_position(self: Setting[MagneticPointGroup], x: FractionArrayLike) -> MagneticWyckoffPosition; wyckoff_position(self: Setting[MagneticPointGroup], x: FloatArrayLike, *, tolerance: float = EPSILON) -> MagneticWyckoffPosition; wyckoff_position(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey], x: FractionArrayLike) -> WyckoffPosition; wyckoff_position(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey], x: FloatArrayLike, *, tolerance: float = EPSILON) -> WyckoffPosition; wyckoff_position(self: Setting[PointGroupKey \| AffineGroupKey], x: FractionArrayLike) -> WyckoffPosition \| MagneticWyckoffPosition; wyckoff_position(self: Setting[PointGroupKey \| AffineGroupKey], x: FloatArrayLike, *, tolerance: float = EPSILON) -> WyckoffPosition \| MagneticWyckoffPosition` | `wyckoffPosition(this: Setting<MagneticPointGroup>, x: Rational[]): MagneticWyckoffPosition; wyckoffPosition(this: Setting<MagneticPointGroup>, x: number[], options?: { tolerance?: number }): MagneticWyckoffPosition; wyckoffPosition(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey>, x: Rational[]): WyckoffPosition; wyckoffPosition(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey>, x: number[], options?: { tolerance?: number }): WyckoffPosition; wyckoffPosition(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>, x: Rational[]): WyckoffPosition \| MagneticWyckoffPosition; wyckoffPosition(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>, x: number[], options?: { tolerance?: number }): WyckoffPosition \| MagneticWyckoffPosition` | All families; overloads per family and by the kind of point, the tolerance only with a floating-point point (rule S), and two for a setting whose family the type does not tell. |
| `Setting::wyckoff_position_with` | `wyckoff_position(x, *, tolerance)` | `wyckoffPosition(x, { tolerance })` | **Folded:** into `wyckoff_position` (rule O). |
| `Setting::wyckoff_positions` | `wyckoff_positions(self: Setting[MagneticPointGroup]) -> list[MagneticWyckoffPosition]; wyckoff_positions(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey]) -> list[WyckoffPosition]; wyckoff_positions(self: Setting[PointGroupKey \| AffineGroupKey]) -> list[WyckoffPosition] \| list[MagneticWyckoffPosition]` | `wyckoffPositions(this: Setting<MagneticPointGroup>): MagneticWyckoffPosition[]; wyckoffPositions(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup \| AffineGroupKey>): WyckoffPosition[]; wyckoffPositions(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): WyckoffPosition[] \| MagneticWyckoffPosition[]` | All families; overloads per family, and one for a setting whose family the type does not tell. |
| `Setting::symmetry_elements` | `symmetry_elements() -> list[SymmetryElement]` | `symmetryElements(): SymmetryElement[]` | All families. |
| `Setting::symmetry_elements_in` | `symmetry_elements_in(self: Setting[AffineGroupKey], lower: FractionArrayLike, upper: FractionArrayLike) -> list[SymmetryElement]` | `symmetryElementsIn(this: Setting<AffineGroupKey>, lower: Rational[], upper: Rational[]): SymmetryElement[]` | PG, FG, LG. |
| `Setting::cartesian_operations` | `cartesian_operations(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> list[CartesianOp]; cartesian_operations(self: Setting[MagneticPointGroup]) -> list[CartesianOp[bool]]; cartesian_operations(self: Setting[PointGroupKey]) -> list[CartesianOp[bool \| None]]` | `cartesianOperations(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): CartesianOp[]; cartesianOperations(this: Setting<MagneticPointGroup>): CartesianOp<boolean>[]; cartesianOperations(this: Setting<PointGroupKey>): CartesianOp<boolean \| undefined>[]` | CC, MPG, PPG, LPG; overloads per family, the operations of a magnetic point group with their time reversal (decision 4), and one for a setting whose family the type does not tell. |
| `Setting::cartesian_generators` | `cartesian_generators(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> list[CartesianOp]; cartesian_generators(self: Setting[MagneticPointGroup]) -> list[CartesianOp[bool]]; cartesian_generators(self: Setting[PointGroupKey]) -> list[CartesianOp[bool \| None]]` | `cartesianGenerators(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): CartesianOp[]; cartesianGenerators(this: Setting<MagneticPointGroup>): CartesianOp<boolean>[]; cartesianGenerators(this: Setting<PointGroupKey>): CartesianOp<boolean \| undefined>[]` | CC, MPG, PPG, LPG; overloads as `cartesian_operations`, the generators of `generators` in their order. |
| `Setting::lattice_basis` | `lattice_basis(self: Setting[PointGroupKey]) -> LatticeBasis` | `latticeBasis(this: Setting<PointGroupKey>): LatticeBasis` | CC, MPG, PPG, LPG. |
| `Setting::cartesian_group` | `cartesian_group(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> CartesianGroup; cartesian_group(self: Setting[MagneticPointGroup]) -> CartesianGroup[bool]; cartesian_group(self: Setting[PointGroupKey]) -> CartesianGroup[bool \| None]` | `cartesianGroup(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): CartesianGroup; cartesianGroup(this: Setting<MagneticPointGroup>): CartesianGroup<boolean>; cartesianGroup(this: Setting<PointGroupKey>): CartesianGroup<boolean \| undefined>` | CC, MPG, PPG, LPG; overloads as `cartesian_operations`. The group of the catalogue, a handle to static data (only the handle is released). |
| `Setting::cartesian_wyckoff_position` | `cartesian_wyckoff_position(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup], direction: FloatArrayLike, *, tolerance: float = EPSILON) -> WyckoffPosition; cartesian_wyckoff_position(self: Setting[MagneticPointGroup], direction: FloatArrayLike, *, tolerance: float = EPSILON) -> MagneticWyckoffPosition; cartesian_wyckoff_position(self: Setting[PointGroupKey], direction: FloatArrayLike, *, tolerance: float = EPSILON) -> WyckoffPosition \| MagneticWyckoffPosition` | `cartesianWyckoffPosition(this: Setting<MagneticPointGroup>, direction: number[], options?: { tolerance?: number }): MagneticWyckoffPosition; cartesianWyckoffPosition(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>, direction: number[], options?: { tolerance?: number }): WyckoffPosition; cartesianWyckoffPosition(this: Setting<PointGroupKey>, direction: number[], options?: { tolerance?: number }): WyckoffPosition \| MagneticWyckoffPosition` | CC, MPG, PPG, LPG; overloads as `cartesian_operations`. |
| `Setting::cartesian_wyckoff_position_with` | `cartesian_wyckoff_position(direction, *, tolerance)` | `cartesianWyckoffPosition(direction, { tolerance })` | **Folded:** into `cartesian_wyckoff_position` (rule O). |
| `Setting::point_group_map` | `point_group_map(self: Setting[AffineGroupKey]) -> PointGroupMap` | `pointGroupMap(this: Setting<AffineGroupKey>): PointGroupMap` | PG, FG, LG. A `PointGroupMap` handle (rule Q). |
| `Setting::point_group` | `point_group(self: Setting[PlaneGroup \| FriezeGroup]) -> Setting[PlanePointGroup]; point_group(self: Setting[LineGroup]) -> Setting[LinePointGroup]; point_group(self: Setting[AffineGroupKey]) -> Setting[PlanePointGroup] \| Setting[LinePointGroup]` | `pointGroup(this: Setting<PlaneGroup \| FriezeGroup>): Setting<PlanePointGroup>; pointGroup(this: Setting<LineGroup>): Setting<LinePointGroup>; pointGroup(this: Setting<AffineGroupKey>): Setting<PlanePointGroup> \| Setting<LinePointGroup>` | PG, FG, LG; overloads per family, and one for a setting whose family the type does not tell (decision 3). |
| `Setting::family_group_map` | `family_group_map(self: Setting[MagneticPointGroup]) -> FamilyGroupMap[CrystalClass]` | `familyGroupMap(this: Setting<MagneticPointGroup>): FamilyGroupMap<CrystalClass>` | MPG. |
| `Setting::unitary_subgroup` | `unitary_subgroup(self: Setting[MagneticPointGroup]) -> Identified[CrystalClass]` | `unitarySubgroup(this: Setting<MagneticPointGroup>): Identified<CrystalClass>` | MPG. |
| `Setting::unique_axis` | `unique_axis(self: Setting[CrystalClass \| MagneticPointGroup]) -> UniqueAxis \| None` | `uniqueAxis(this: Setting<CrystalClass \| MagneticPointGroup>): UniqueAxis \| undefined` | CC, MPG. Several impl blocks: `Setting<CrystalClass>`, `Setting<MagneticPointGroup>`; one method. |
| `Setting::axes` | `axes(self: Setting[CrystalClass \| MagneticPointGroup]) -> AxialSystem \| None` | `axes(this: Setting<CrystalClass \| MagneticPointGroup>): AxialSystem \| undefined` | CC, MPG. Several impl blocks: `Setting<CrystalClass>`, `Setting<MagneticPointGroup>`; one method. |
| `Setting::cell_restrictions` | `cell_restrictions(self: Setting[PointGroupKey]) -> CellRestrictions` | `cellRestrictions(this: Setting<PointGroupKey>): CellRestrictions` | CC, MPG, PPG, LPG. |
| `Setting::key` | `key() -> K` | `key(): K` | All families. |
| `Setting::number` | `number() -> int` | `number(): number` | All families. |
| `Setting::is_standard` | `is_standard() -> bool` | `isStandard(): boolean` | All families. |
| `Setting::operations` | `operations(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> list[PointOp]; operations(self: Setting[MagneticPointGroup]) -> list[PointOp[bool]]; operations(self: Setting[AffineGroupKey]) -> list[AffineOp]; operations(self: Setting[PointGroupKey \| AffineGroupKey]) -> list[SymOp[bool \| None, FractionArray \| None]]` | `operations(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): PointOp[]; operations(this: Setting<MagneticPointGroup>): PointOp<boolean>[]; operations(this: Setting<AffineGroupKey>): AffineOp[]; operations(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): SymOp<boolean \| undefined, Rational[] \| undefined>[]` | All families; overloads per family, and one for a setting whose family the type does not tell. |
| `Setting::generators` | `generators(self: Setting[CrystalClass \| PlanePointGroup \| LinePointGroup]) -> list[PointOp]; generators(self: Setting[MagneticPointGroup]) -> list[PointOp[bool]]; generators(self: Setting[AffineGroupKey]) -> list[AffineOp]; generators(self: Setting[PointGroupKey \| AffineGroupKey]) -> list[SymOp[bool \| None, FractionArray \| None]]` | `generators(this: Setting<CrystalClass \| PlanePointGroup \| LinePointGroup>): PointOp[]; generators(this: Setting<MagneticPointGroup>): PointOp<boolean>[]; generators(this: Setting<AffineGroupKey>): AffineOp[]; generators(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): SymOp<boolean \| undefined, Rational[] \| undefined>[]` | All families; overloads as `operations`. |
| `Setting::change_from_standard` | `change_from_standard() -> CoordinateChange` | `changeFromStandard(): CoordinateChange` | All families. |
| `Setting::symbol` | `symbol() -> str` | `symbol(): string` | All families. |
| `Setting::full_symbol` | `full_symbol() -> str` | `fullSymbol(): string` | All families. |
| `Setting::tensor_form` | `tensor_form(self: Setting[CrystalClass], spec: TensorSpec) -> TensorForm; tensor_form(self: Setting[MagneticPointGroup], spec: MagneticTensorSpec) -> TensorForm` | `tensorForm(this: Setting<CrystalClass>, spec: TensorSpec): TensorForm; tensorForm(this: Setting<MagneticPointGroup>, spec: MagneticTensorSpec): TensorForm` | CC, MPG; overloads per family. Its result is one type, so that it has no overload for a setting whose family the type does not tell (decision 3): the argument depends on the family, and one of either kind would take the wrong specification of a known family too. A specification of the other kind, which the types refuse, is a `TypeError` at run time, the one refusal of `CartesianGroup::tensor_form`. |
| `SettingQuery` | — | — | **Folded:** into the keyword arguments of `setting_with` (the options object of `settingWith`) of each key type, with the criteria of its family only. |
| `FamilyGroupMap` | `class FamilyGroupMap(Generic[F])` | `class FamilyGroupMap<F extends Exclude<CatalogueKey, BlackWhitePointGroup>>` | A result value with methods (rule R). Traits: Eq. |
| `FamilyGroupMap::setting` | `setting() -> Setting[F]` | `setting(): Setting<F>` |  |
| `FamilyGroupMap::correspondence` | `correspondence() -> list[int]` | `correspondence(): number[]` |  |
| `CrystalFormTypes` | — | — | **Excluded:** the crystal form types of the dimension `N`, a marker for `CrystalForm::form_type`; the binding types the form type instead (decision 2). |
| `FormTypes` | — | — | **Excluded:** as `CrystalFormTypes`. |

## Descriptions of operations

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `OperationDescription` | `class OperationDescription` | `class OperationDescription` | Fields only, but with a text form: a value class (rule R). `FromStr` needs the dimension where the text does not give it (decision 2). Traits: Display, FromStr, Eq, Hash. |
| `OperationDescription::kind` | `kind: OperationKind` | `readonly kind: OperationKind` |  |
| `OperationDescription::n` | `n: int` | `readonly n: number` |  |
| `OperationDescription::axis` | `axis: Uvw \| None` | `readonly axis: Uvw \| undefined` | The `Uvw` of the axis or normal. |
| `OperationDescription::sense` | `sense: Sense \| None` | `readonly sense: Sense \| undefined` |  |
| `OperationDescription::has_time_reversal` | `has_time_reversal: bool` | `readonly hasTimeReversal: boolean` |  |
| `AffineOperationDescription` | `class AffineOperationDescription` | `class AffineOperationDescription` | A value class: fields and a method (rule R). Traits: Eq, Hash. |
| `AffineOperationDescription::kind` | `kind: AffineOperationKind` | `readonly kind: AffineOperationKind` |  |
| `AffineOperationDescription::linear` | `linear: OperationDescription` | `readonly linear: OperationDescription` |  |
| `AffineOperationDescription::translation` | `translation: FractionArray \| None` | `readonly translation: Rational[] \| undefined` |  |
| `AffineOperationDescription::location` | `location: Coordinates \| None` | `readonly location: Coordinates \| undefined` |  |
| `AffineOperationDescription::intrinsic_translation` | `intrinsic_translation: FractionArray \| None` | `readonly intrinsicTranslation: Rational[] \| undefined` |  |
| `AffineOperationDescription::inversion_point` | `inversion_point: FractionArray \| None` | `readonly inversionPoint: Rational[] \| undefined` |  |
| `AffineOperationDescription::line_direction` | `line_direction() -> Uvw \| None` | `lineDirection(): Uvw \| undefined` |  |
| `AffineOperationDescription::symbol` | `symbol() -> str` | `symbol(): string` | Of the plane and the line (`AffineOperationDescription<2>`, `<1>`): raises `ValueError` (`RangeError`) for N = 3 (decision 17). |
| `OperationKind` | `class OperationKind(enum.Enum)` | `type OperationKind = 'Identity' \| 'Inversion' \| 'Rotation' \| 'Rotoinversion' \| 'Reflection'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `OperationKind::ALL` | `list(OperationKind)` | `OperationKind.ALL: OperationKind[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `AffineOperationKind` | `class AffineOperationKind(enum.Enum)` | `type AffineOperationKind = 'Identity' \| 'Translation' \| 'Rotation' \| 'ScrewRotation' \| 'Inversion' \| 'Rotoinversion' \| 'Reflection' \| 'GlideReflection'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `AffineOperationKind::ALL` | `list(AffineOperationKind)` | `AffineOperationKind.ALL: AffineOperationKind[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `Sense` | `class Sense(enum.Enum)` | `type Sense = 'Plus' \| 'Minus'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `Sense::ALL` | `list(Sense)` | `Sense.ALL: Sense[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |

## Site symmetry, orbits and Wyckoff positions

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `Site` | `Site = Uvw \| Hkl \| Point` | `type Site = Uvw \| Hkl \| Point` | A sealed trait of the argument types of `site_symmetry` and `orbit`: a union type alias (rule S). |
| `Site::Translation` | `IntArray` | `number[]` | **Array:** the lattice translation of an entry of `SiteSymmetry::translations`, `Vector<i64, N>` for every kind of site. |
| `Direction` | `Direction = Uvw \| Hkl` | `type Direction = Uvw \| Hkl` | A union type alias (rule S). |
| `Point` | `Point = FractionArrayLike \| FloatArrayLike` | `type Point = Rational[] \| number[]` | A union type alias of the input of a point (rule S): exact or floating point by the type of the entries (rule N). It names points only; other exact-or-floating input has overloads. |
| `SiteSymmetry` | `class SiteSymmetry(Generic[X, O])` | `class SiteSymmetry<X extends Site, O>` | A result value with fields and a method (rule R); `X` the result type of the site: `Uvw`, `Hkl`, `FractionArray`, `FloatArray`; `O` the operation of the group asked: `PointOp` (`PointOp[bool]` of a magnetic point group), `AffineOp`, `CartesianOp` (`CartesianOp[bool]` of a Cartesian group with time reversal). Traits: Eq. |
| `SiteSymmetry::site` | `site: X` | `readonly site: X` |  |
| `SiteSymmetry::operations` | `operations: list[int]` | `readonly operations: number[]` |  |
| `SiteSymmetry::group` | `group: list[O]` | `readonly group: O[]` | The operations of the site-symmetry group, (W, w + t) for a point of a group with translations. |
| `SiteSymmetry::translations` | `translations: list[IntArray]` | `readonly translations: number[][]` |  |
| `SiteSymmetry::multiplicity` | `multiplicity: int` | `readonly multiplicity: number` |  |
| `SiteSymmetry::is_general` | `is_general: bool` | `readonly isGeneral: boolean` |  |
| `SiteSymmetry::point_group` | `point_group(self: SiteSymmetry[Site, PointOp \| AffineOp]) -> Identified[CrystalClass] \| Identified[PlanePointGroup] \| Identified[LinePointGroup]; point_group(self: SiteSymmetry[Site, PointOp[bool]]) -> Identified[MagneticPointGroup]; point_group(self: SiteSymmetry[Site, SymOp[bool \| None, FractionArray \| None]]) -> Identified[CrystalClass] \| Identified[PlanePointGroup] \| Identified[LinePointGroup] \| Identified[MagneticPointGroup]; point_group(self: SiteSymmetry[FloatArray, CartesianOp[None]]) -> CartesianIdentified[LinePointGroup] \| CartesianIdentified[PlanePointGroup] \| CartesianIdentified[CrystalClass] \| None; point_group(self: SiteSymmetry[FloatArray, CartesianOp[bool]]) -> CartesianIdentified[MagneticPointGroup] \| None; point_group(self: SiteSymmetry[FloatArray, CartesianOp[bool \| None]]) -> CartesianIdentified[LinePointGroup] \| CartesianIdentified[PlanePointGroup] \| CartesianIdentified[CrystalClass] \| CartesianIdentified[MagneticPointGroup] \| None` | `pointGroup(this: SiteSymmetry<Site, PointOp \| AffineOp>): Identified<CrystalClass> \| Identified<PlanePointGroup> \| Identified<LinePointGroup>; pointGroup(this: SiteSymmetry<Site, PointOp<boolean>>): Identified<MagneticPointGroup>; pointGroup(this: SiteSymmetry<Site, PointOp<boolean \| undefined> \| AffineOp<boolean \| undefined>>): Identified<CrystalClass> \| Identified<PlanePointGroup> \| Identified<LinePointGroup> \| Identified<MagneticPointGroup>; pointGroup(this: SiteSymmetry<number[], CartesianOp>): CartesianIdentified<LinePointGroup> \| CartesianIdentified<PlanePointGroup> \| CartesianIdentified<CrystalClass> \| undefined; pointGroup(this: SiteSymmetry<number[], CartesianOp<boolean>>): CartesianIdentified<MagneticPointGroup> \| undefined; pointGroup(this: SiteSymmetry<Site, PointOp<boolean \| undefined> \| AffineOp<boolean \| undefined>> \| SiteSymmetry<number[], CartesianOp<boolean \| undefined>>): Identified<CrystalClass> \| Identified<PlanePointGroup> \| Identified<LinePointGroup> \| Identified<MagneticPointGroup> \| CartesianIdentified<LinePointGroup> \| CartesianIdentified<PlanePointGroup> \| CartesianIdentified<CrystalClass> \| CartesianIdentified<MagneticPointGroup> \| undefined` | Overloads per operation (two impl blocks: `SymOp`, `CartesianOp`); the key type by N and the time reversal (decision 2), and one for a site symmetry whose kind of operation the type does not tell (`SiteSymmetry.fromJSON`), in TypeScript one for the operations of either impl block, as `SiteSymmetry.fromJSON` reads either (decision 22). The site of a frieze group has a plane point group. Cartesian operations with time reversal, as those of `CartesianGroup::point_group`: of space only, `ValueError` (`RangeError`, decision 17) on the line and in the plane. |
| `OrbitEntry` | `class OrbitEntry(Generic[X])` | `class OrbitEntry<X>` | Fields only, a class as its image may be a class (rule R). Traits: Eq. |
| `OrbitEntry::image` | `image: X` | `readonly image: X` |  |
| `OrbitEntry::operations` | `operations: list[int]` | `readonly operations: number[]` |  |
| `WyckoffPosition` | `class WyckoffPosition` | `class WyckoffPosition` | A result value with methods (rule R). Traits: Eq. |
| `WyckoffPosition::letter` | `letter() -> str` | `letter(): string` | A `char`: a string of one character. |
| `WyckoffPosition::multiplicity` | `multiplicity() -> int` | `multiplicity(): number` |  |
| `WyckoffPosition::site_symmetry_symbol` | `site_symmetry_symbol() -> str` | `siteSymmetrySymbol(): string` |  |
| `WyckoffPosition::coordinates` | `coordinates() -> list[Coordinates]` | `coordinates(): Coordinates[]` |  |
| `WyckoffPosition::site_symmetry_operations` | `site_symmetry_operations() -> list[int]` | `siteSymmetryOperations(): number[]` |  |
| `MagneticWyckoffPosition` | `class MagneticWyckoffPosition` | `class MagneticWyckoffPosition` | A result value with methods (rule R). Traits: PartialEq. |
| `MagneticWyckoffPosition::letter` | `letter() -> str` | `letter(): string` | A `char`. |
| `MagneticWyckoffPosition::multiplicity` | `multiplicity() -> int` | `multiplicity(): number` |  |
| `MagneticWyckoffPosition::site_symmetry_symbol` | `site_symmetry_symbol() -> str` | `siteSymmetrySymbol(): string` |  |
| `MagneticWyckoffPosition::coordinates` | `coordinates() -> list[Coordinates]` | `coordinates(): Coordinates[]` |  |
| `MagneticWyckoffPosition::site_symmetry_operations` | `site_symmetry_operations() -> list[int]` | `siteSymmetryOperations(): number[]` |  |
| `MagneticWyckoffPosition::moments` | `moments() -> list[IntArray]` | `moments(): number[][][]` | One integer matrix per coordinate: the components of the moment along the basis vectors, the columns the coefficients of u, v, w (`[u,2u,0]`). |
| `WyckoffDistance` | `class WyckoffDistance(Generic[P])` | `class WyckoffDistance<P>` | Fields only, a class as it holds a `WyckoffPosition` (rule R); one generic type over the kind of point, `FractionArray` (`Rational[]`) or `FloatArray` (`number[]`); the distance is `Fraction` (`Rational`) for an exact point and `float` (`number`) for a floating-point one, so that `D` needs no parameter. Traits: PartialEq. |
| `WyckoffDistance::position` | `position: WyckoffPosition` | `readonly position: WyckoffPosition` |  |
| `WyckoffDistance::point` | `point: P` | `readonly point: P` |  |
| `WyckoffDistance::distance` | `distance: Fraction \| float` | `readonly distance: Rational \| number` | By `P`, as above. |
| `WyckoffDistanceOptions` | — | — | **Folded:** into the keyword arguments (options) of `wyckoff_distances` (rule O). |
| `Coordinates` | `class Coordinates` | `class Coordinates` | Fields with a text form (`x,-x,z`): a value class (rule R); the text gives `N`. Made of the object of its fields, as the crate's struct (decision 21): TypeScript `new Coordinates({ linear, constant })`; Python of its fields, `Coordinates(linear: IntArrayLike, constant: FractionArrayLike)`, so that its text is read by `Coordinates.parse(text)` (rule T). Traits: Display, FromStr, Eq, Hash. |
| `Coordinates::linear` | `linear: IntArray` | `readonly linear: number[][]` |  |
| `Coordinates::constant` | `constant: FractionArray` | `readonly constant: Rational[]` |  |
| `Coordinates::from_linear` | `static from_linear(linear: IntArrayLike) -> Coordinates` | `static fromLinear(linear: number[][]): Coordinates` |  |
| `Coordinates::substitute` | `substitute(values: FractionArrayLike) -> FractionArray; substitute(values: FloatArrayLike) -> FloatArray` | `substitute(values: Rational[]): Rational[]; substitute(values: number[]): number[]` | Overloads as of `CoordinateChange::point`. |

## Symmetry elements and asymmetric units

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `SymmetryElement` | `class SymmetryElement` | `class SymmetryElement` | Fields and a method: a value class (rule R). Traits: Eq, Hash. |
| `SymmetryElement::kind` | `kind: SymmetryElementKind` | `readonly kind: SymmetryElementKind` |  |
| `SymmetryElement::n` | `n: int` | `readonly n: number` |  |
| `SymmetryElement::location` | `location: Coordinates` | `readonly location: Coordinates` |  |
| `SymmetryElement::axis` | `axis: Uvw \| None` | `readonly axis: Uvw \| undefined` |  |
| `SymmetryElement::intrinsic_translation` | `intrinsic_translation: FractionArray \| None` | `readonly intrinsicTranslation: Rational[] \| undefined` |  |
| `SymmetryElement::inversion_point` | `inversion_point: FractionArray \| None` | `readonly inversionPoint: Rational[] \| undefined` |  |
| `SymmetryElement::has_time_reversal` | `has_time_reversal: bool` | `readonly hasTimeReversal: boolean` |  |
| `SymmetryElement::dimension` | `dimension() -> int` | `dimension(): number` |  |
| `SymmetryElementKind` | `class SymmetryElementKind(enum.Enum)` | `type SymmetryElementKind = 'Mirror' \| 'Glide' \| 'Rotation' \| 'Screw' \| 'Rotoinversion' \| 'Centre'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `SymmetryElementKind::ALL` | `list(SymmetryElementKind)` | `SymmetryElementKind.ALL: SymmetryElementKind[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `SymbolPosition` | `class SymbolPosition` | `class SymbolPosition` | Fields only, a class as it holds `DirectionElements` (rule R). Traits: Eq. |
| `SymbolPosition::position` | `position: int` | `readonly position: number` |  |
| `SymbolPosition::symbol` | `symbol: str \| None` | `readonly symbol: string \| undefined` |  |
| `SymbolPosition::directions` | `directions: list[DirectionElements]` | `readonly directions: DirectionElements[]` |  |
| `DirectionElements` | `class DirectionElements` | `class DirectionElements` | A result value with methods (rule R). Traits: Eq, Hash. |
| `DirectionElements::direction` | `direction() -> Uvw` | `direction(): Uvw` |  |
| `DirectionElements::has_mirror` | `has_mirror() -> bool` | `hasMirror(): boolean` |  |
| `DirectionElements::rotation` | `rotation() -> int \| None` | `rotation(): number \| undefined` | Of space only (`DirectionElements<3>`): raises `ValueError` (`RangeError`) for N ≠ 3 (decision 17). |
| `DirectionElements::rotoinversion` | `rotoinversion() -> int \| None` | `rotoinversion(): number \| undefined` | As `rotation`. |
| `AsymmetricUnit` | `class AsymmetricUnit` | `class AsymmetricUnit` | A result value with methods and a text (rule R). Traits: Display, Eq. |
| `AsymmetricUnit::edges` | `edges() -> list[int]` | `edges(): number[]` | Of the plane only (`AsymmetricUnit<2>`): raises `ValueError` (`RangeError`) for N ≠ 2 (decision 17). |
| `AsymmetricUnit::inequalities` | `inequalities() -> list[Inequality]` | `inequalities(): Inequality[]` |  |
| `AsymmetricUnit::conditions` | `conditions() -> list[AsymmetricUnitCondition]` | `conditions(): AsymmetricUnitCondition[]` |  |
| `AsymmetricUnit::vertices` | `vertices() -> list[FractionArray]` | `vertices(): Rational[][]` |  |
| `AsymmetricUnit::facets` | `facets() -> list[Facet]` | `facets(): Facet[]` |  |
| `AsymmetricUnit::directions` | `directions() -> list[IntArray]` | `directions(): number[][]` |  |
| `AsymmetricUnitCondition` | `class AsymmetricUnitCondition` | `class AsymmetricUnitCondition` | A result value with a text (rule R). Traits: Display, Eq, Hash. |
| `AsymmetricUnitCondition::inequalities` | `inequalities() -> list[Inequality]` | `inequalities(): Inequality[]` |  |
| `Inequality` | `class Inequality` | `class Inequality` | Fields with a text form (`x ≤ 1/2`): a value class (rule R). Made of the object of its fields, as the crate's struct (decision 21): TypeScript `new Inequality({ coefficients, bound })`; Python of its fields, `Inequality(coefficients: IntArrayLike, bound: int)`. Its text, which does not give `N`, is read with the dimension (decision 2): `Inequality.parse(text, *, dimension)`, `Inequality.parse(text, dimension)`. Traits: Display, FromStr, Eq, Hash. |
| `Inequality::coefficients` | `coefficients: IntArray` | `readonly coefficients: number[]` |  |
| `Inequality::bound` | `bound: int` | `readonly bound: number` |  |
| `Facet` | `class Facet` | `interface Facet` | Fields only. Traits: Eq, Hash. |
| `Facet::inequality` | `inequality: int` | `readonly inequality: number` |  |
| `Facet::vertices` | `vertices: list[int]` | `readonly vertices: number[]` |  |

## Crystal forms and indices

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `CrystalForm` | `class CrystalForm(Generic[F])` | `class CrystalForm<F>` | One generic type (rule G), generic over its form type `F` in place of `N` (decision 2). A result value with methods. Traits: Eq. |
| `CrystalForm::letter` | `letter() -> str` | `letter(): string` | A `char`. |
| `CrystalForm::multiplicity` | `multiplicity() -> int` | `multiplicity(): number` |  |
| `CrystalForm::face_symmetry_symbol` | `face_symmetry_symbol() -> str` | `faceSymmetrySymbol(): string` |  |
| `CrystalForm::face_symmetry_operations` | `face_symmetry_operations() -> list[int]` | `faceSymmetryOperations(): number[]` |  |
| `CrystalForm::is_basic` | `is_basic() -> bool` | `isBasic(): boolean` |  |
| `CrystalForm::form_type` | `form_type() -> F` | `formType(): F` |  |
| `CrystalForm::miller_indices` | `miller_indices() -> SymbolicIndices` | `millerIndices(): SymbolicIndices` |  |
| `SymbolicIndices` | `class SymbolicIndices` | `class SymbolicIndices` | A value class with a text form; `FromStr` needs the dimension (decision 2). The crate makes it from its text only: TypeScript has no public constructor, and its JSON form is the text that the crate writes and the dimension, `{ text, dimension }`, which `fromJSON` reads as `parse` does (decision 21). Traits: Display, FromStr, Eq, Hash. |
| `SymbolicIndices::indices` | `indices() -> list[SymbolicIndex]` | `indices(): SymbolicIndex[]` |  |
| `SymbolicIndices::has_i` | `has_i() -> bool` | `hasI(): boolean` |  |
| `SymbolicIndices::i` | `i() -> SymbolicIndex \| None` | `i(): SymbolicIndex \| undefined` |  |
| `SymbolicIndices::substitute` | `substitute(values: Hkl) -> Hkl` | `substitute(values: Hkl): Hkl` |  |
| `SymbolicDirection` | `class SymbolicDirection` | `class SymbolicDirection` | As `SymbolicIndices`. Traits: Display, FromStr, Eq, Hash. |
| `SymbolicDirection::coefficients` | `coefficients() -> IntArray` | `coefficients(): number[][]` | A row for each index. |
| `SymbolicDirection::single` | `single() -> Uvw \| None` | `single(): Uvw \| undefined` |  |
| `SymbolicDirection::contains` | `contains(direction: Uvw) -> bool` | `contains(direction: Uvw): boolean` |  |
| `SymbolicDirection::substitute` | `substitute(values: Uvw) -> Uvw` | `substitute(values: Uvw): Uvw` |  |
| `SymbolicIndex` | `class SymbolicIndex` | `class SymbolicIndex` | A value class: `SymbolicIndex([-1, 2, 0], 0)` or `SymbolicIndex("2k-h", dimension=3)`; TypeScript `new SymbolicIndex([-1, 2, 0], 0)`, `SymbolicIndex.parse('2k-h', 3)` (decision 2). `N` is the number of coefficients; the text and `Default` take the dimension, `SymbolicIndex.default(dimension)` (decision 2). Its JSON form is its coefficients and constant, `{ coefficients, constant }`. Traits: Display, FromStr, Eq, Hash, Default. |
| `SymbolicIndex::new` | `SymbolicIndex(coefficients: IntArrayLike, constant: int); SymbolicIndex(coefficients: str, constant: None = None, *, dimension: int)` | `new SymbolicIndex(coefficients: number[], constant: number)` | Python: the constructor also reads the text with its dimension (`FromStr`, rule T), its second signature. |
| `SymbolicIndex::coefficients` | `coefficients() -> IntArray` | `coefficients(): number[]` |  |
| `SymbolicIndex::constant` | `constant() -> int` | `constant(): number` |  |
| `SymbolicIndex::value` | `value(values: Hkl) -> int` | `value(values: Hkl): number` | `values` of the dimension of the form; another is an error of decision 17. |
| `Hkl` | `class Hkl` | `class Hkl` | A value class: `Hkl(1, 0, 0)` or `Hkl("(100)", dimension=3)`; TypeScript `new Hkl(1, 0, 0)`, `Hkl.parse('(100)', 3)` (decision 2). The indices as arguments in place of the crate's array. Traits: Display, FromStr, Eq, Hash, Ord. |
| `Hkl::0` | `indices: IntArray` | `readonly indices: number[]` | The tuple field, named as `Hkil::indices` (the crate keeps the tuple field). |
| `Hkl::reduced` | `reduced() -> Hkl` | `reduced(): Hkl` |  |
| `Hkl::to_hkil` | `to_hkil() -> Hkil` | `toHkil(): Hkil` | Of space only (`Hkl<3>`): raises `ValueError` (`RangeError`) for N ≠ 3 (decision 17) |
| `Hkl::zone_axis` | `zone_axis(other: Hkl) -> Uvw \| None` | `zoneAxis(other: Hkl): Uvw \| undefined` | Of space only (`Hkl<3>`): raises `ValueError` (`RangeError`) for N ≠ 3 (decision 17) |
| `Uvw` | `class Uvw` | `class Uvw` | As `Hkl`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `Uvw::0` | `indices: IntArray` | `readonly indices: number[]` | The tuple field, named as `Uvtw::indices` (the crate keeps the tuple field). |
| `Uvw::reduced` | `reduced() -> Uvw` | `reduced(): Uvw` |  |
| `Uvw::to_uvtw` | `to_uvtw() -> Uvtw` | `toUvtw(): Uvtw` | Of space only (`Uvw<3>`): raises `ValueError` (`RangeError`) for N ≠ 3 (decision 17) |
| `Hkil` | `class Hkil` | `class Hkil` | A value class. Traits: Display, FromStr, Eq, Hash, Ord. |
| `Hkil::new` | `Hkil(h: int, k: int, i: int, l: int); Hkil(text: str)` | `new Hkil(h: number, k: number, i: number, l: number)` | Four arguments in place of the crate's array `[i64; 4]`. Python: the constructor also reads the text (`FromStr`, rule T), its second signature; TypeScript `Hkil.parse(text)`. |
| `Hkil::indices` | `indices() -> IntArray` | `indices(): number[]` |  |
| `Hkil::to_hkl` | `to_hkl() -> Hkl` | `toHkl(): Hkl` |  |
| `Uvtw` | `class Uvtw` | `class Uvtw` | A value class. Traits: Display, FromStr, Eq, Hash, Ord. |
| `Uvtw::new` | `Uvtw(u: int, v: int, t: int, w: int); Uvtw(text: str)` | `new Uvtw(u: number, v: number, t: number, w: number)` | Four arguments in place of the crate's array `[i64; 4]`, and the text, as `Hkil::new`. |
| `Uvtw::indices` | `indices() -> IntArray` | `indices(): number[]` |  |
| `Uvtw::to_uvw` | `to_uvw() -> Uvw` | `toUvw(): Uvw` |  |

## Changes of coordinates

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `CoordinateChange` | `class CoordinateChange` | `class CoordinateChange` | A value of which questions are asked (rule Q). Text form (`a-b,a+b,2c;0,0,1/2`): `str(change)` and the static `CoordinateChange.parse(text: str) -> CoordinateChange`, not the constructor, which takes P and p (rule T); TypeScript `toString()` and `CoordinateChange.parse(text: string): CoordinateChange`. The text gives `N` (decision 4). Traits: Display, FromStr, PartialEq, Default. |
| `CoordinateChange::new` | `CoordinateChange(linear: FractionArrayLike, shift: FractionArrayLike)` | `new CoordinateChange(linear: Rational[][], shift: Rational[])` |  |
| `CoordinateChange::from_linear` | `static from_linear(linear: FractionArrayLike) -> CoordinateChange` | `static fromLinear(linear: Rational[][]): CoordinateChange` |  |
| `CoordinateChange::read` | `static read(linear: FloatArrayLike, shift: FloatArrayLike, *, tolerance: float = EPSILON) -> CoordinateChange` | `static read(linear: number[][], shift: number[], options?: { tolerance?: number }): CoordinateChange` |  |
| `CoordinateChange::read_with` | `read(linear, shift, *, tolerance)` | `read(linear, shift, { tolerance })` | **Folded:** into `read` (rule O). |
| `CoordinateChange::identity` | `static identity(dimension: int) -> CoordinateChange` | `static identity(dimension: number): CoordinateChange` | With the dimension (decision 2). |
| `CoordinateChange::linear_part` | `linear_part() -> FractionArray` | `linearPart(): Rational[][]` |  |
| `CoordinateChange::inverse_linear_part` | `inverse_linear_part() -> FractionArray` | `inverseLinearPart(): Rational[][]` |  |
| `CoordinateChange::origin_shift` | `origin_shift() -> FractionArray` | `originShift(): Rational[]` |  |
| `CoordinateChange::inverse` | `inverse() -> CoordinateChange` | `inverse(): CoordinateChange` |  |
| `CoordinateChange::then` | `then(next: CoordinateChange) -> CoordinateChange` | `then(next: CoordinateChange): CoordinateChange` |  |
| `CoordinateChange::point` | `point(x: FractionArrayLike) -> FractionArray; point(x: FloatArrayLike) -> FloatArray` | `point(x: Rational[]): Rational[]; point(x: number[]): number[]` | Overloads: exact or floating point by the type of the entries (rule N). |
| `CoordinateChange::direction` | `direction(uvw: Uvw) -> FractionArray; direction(uvw: FractionArrayLike) -> FractionArray; direction(uvw: FloatArrayLike) -> FloatArray` | `direction(uvw: Uvw): Rational[]; direction(uvw: Rational[]): Rational[]; direction(uvw: number[]): number[]` | Overloads per kind of argument (rule S): a lattice direction and an exact vector give exact coefficients, in general fractions; a vector in floating point gives floating point (rule N). |
| `CoordinateChange::face` | `face(hkl: Hkl) -> FractionArray; face(hkl: FractionArrayLike) -> FractionArray; face(hkl: FloatArrayLike) -> FloatArray` | `face(hkl: Hkl): Rational[]; face(hkl: Rational[]): Rational[]; face(hkl: number[]): number[]` | As `direction`: the Miller indices of a face and an exact vector give exact coefficients, in general fractions. |
| `CoordinateChange::metric` | `metric(g: FloatArrayLike) -> FloatArray` | `metric(g: number[][]): number[][]` |  |
| `DirectVector` | `DirectVector = Uvw \| FractionArrayLike \| FloatArrayLike` | `type DirectVector = Uvw \| Rational[] \| number[]` | A sealed trait of the argument types of `LatticeBasis::direction`, `LatticeBasis::angle_between_directions` and `CoordinateChange::direction`: a union type alias (rule S); a vector exact or floating point by the type of the entries (rule N). |
| `DirectVector::Number` | — | — | **Excluded:** the number of the coefficients in another basis, given in a binding by the result type of each overload (rule S). |
| `ReciprocalVector` | `ReciprocalVector = Hkl \| FractionArrayLike \| FloatArrayLike` | `type ReciprocalVector = Hkl \| Rational[] \| number[]` | A sealed trait of the argument types of `LatticeBasis::face_normal`, `LatticeBasis::angle_between_faces` and `CoordinateChange::face`: a union type alias (rule S); a vector exact or floating point by the type of the entries (rule N). |
| `ReciprocalVector::Number` | — | — | **Excluded:** as `DirectVector::Number`. |

## Groups of a caller and their identification

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `AffineGroup` | `class AffineGroup` | `class AffineGroup` | A group of a caller (rule Q): in TypeScript it holds the crate's prepared group in the WebAssembly module, released by the garbage collector. Traits: PartialEq. |
| `AffineGroup::describe_operations` | `describe_operations() -> list[AffineOperationDescription]` | `describeOperations(): AffineOperationDescription[]` |  |
| `AffineGroup::point_group` | `point_group() -> Identified[CrystalClass] \| Identified[PlanePointGroup] \| Identified[LinePointGroup]` | `pointGroup(): Identified<CrystalClass> \| Identified<PlanePointGroup> \| Identified<LinePointGroup>` | The key type by N (decision 2). |
| `AffineGroup::space_group` | `space_group() -> AffineIdentified[PlaneGroup] \| AffineIdentified[LineGroup]` | `spaceGroup(): AffineIdentified<PlaneGroup> \| AffineIdentified<LineGroup>` | Of N = 1 and 2 (`SpaceGroups<N>`); for N = 3 the crate has no family yet: `ValueError` (`RangeError`, decision 17). |
| `AffineGroup::site_symmetry` | `site_symmetry(point: FractionArrayLike) -> SiteSymmetry[FractionArray, AffineOp]; site_symmetry(point: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, AffineOp]` | `siteSymmetry(point: Rational[]): SiteSymmetry<Rational[], AffineOp>; siteSymmetry(point: number[], options?: { tolerance?: number }): SiteSymmetry<number[], AffineOp>` | Overloads: an exact point, a floating-point point with the tolerance (rule S). |
| `AffineGroup::orbit` | `orbit(point: FractionArrayLike) -> list[OrbitEntry[FractionArray]]; orbit(point: FloatArrayLike, *, tolerance: float = EPSILON) -> list[OrbitEntry[FloatArray]]` | `orbit(point: Rational[]): OrbitEntry<Rational[]>[]; orbit(point: number[], options?: { tolerance?: number }): OrbitEntry<number[]>[]` | Overloads as `site_symmetry`. |
| `AffineGroup::site_symmetry_with` | `site_symmetry(point, *, tolerance)` | `siteSymmetry(point, { tolerance })` | **Folded:** into `site_symmetry` (rule O). |
| `AffineGroup::orbit_with` | `orbit(point, *, tolerance)` | `orbit(point, { tolerance })` | **Folded:** into `orbit` (rule O). |
| `AffineGroup::new` | `AffineGroup(operations: Sequence[AffineOp])` | `new AffineGroup(operations: AffineOp[])` |  |
| `AffineGroup::operations` | `operations() -> list[AffineOp]` | `operations(): AffineOp[]` |  |
| `AffineGroup::reduced_operations` | `reduced_operations() -> list[AffineOp]` | `reducedOperations(): AffineOp[]` |  |
| `AffineGroup::is_complete` | `is_complete() -> bool` | `isComplete(): boolean` |  |
| `AffineGroup::point_group_map` | `point_group_map() -> PointGroupMap` | `pointGroupMap(): PointGroupMap` | A `PointGroupMap` handle (rule Q). |
| `PointGroupMap` | `class PointGroupMap` | `class PointGroupMap` | Prepared by the crate: in TypeScript it holds the crate's value in the WebAssembly module, released by the garbage collector (rule Q, decision 16). Traits: Eq. |
| `PointGroupMap::site_symmetry` | `site_symmetry(direction: Uvw) -> SiteSymmetry[Uvw, PointOp]; site_symmetry(direction: Hkl) -> SiteSymmetry[Hkl, PointOp]` | `siteSymmetry(direction: Uvw): SiteSymmetry<Uvw, PointOp>; siteSymmetry(direction: Hkl): SiteSymmetry<Hkl, PointOp>` | Overloads: `Uvw`, `Hkl` (rule S). |
| `PointGroupMap::orbit` | `orbit(direction: Uvw) -> list[OrbitEntry[Uvw]]; orbit(direction: Hkl) -> list[OrbitEntry[Hkl]]` | `orbit(direction: Uvw): OrbitEntry<Uvw>[]; orbit(direction: Hkl): OrbitEntry<Hkl>[]` | Overloads: `Uvw`, `Hkl` (rule S). |
| `PointGroupMap::operations` | `operations() -> list[PointOp]` | `operations(): PointOp[]` |  |
| `PointGroupMap::correspondence` | `correspondence() -> list[int]` | `correspondence(): number[]` |  |
| `PointGroupMap::coset` | `coset(index: int) -> list[int]` | `coset(index: number): number[]` | An iterator of the crate: a list (rule R). |
| `Identified` | `class Identified(Generic[K])` | `class Identified<K>` | One generic type (rule G), `K` covariant; a result value with methods. Traits: PartialEq. |
| `Identified::key` | `key() -> K` | `key(): K` |  |
| `Identified::setting` | `setting() -> Setting[K] \| None` | `setting(): Setting<K> \| undefined` |  |
| `Identified::change_from_standard` | `change_from_standard() -> CoordinateChange` | `changeFromStandard(): CoordinateChange` |  |
| `Identified::correspondence` | `correspondence() -> list[int]` | `correspondence(): number[]` |  |
| `AffineIdentified` | `class AffineIdentified(Generic[K])` | `class AffineIdentified<K>` | One generic type (rule G), `K` covariant; a result value with methods. Traits: PartialEq. |
| `AffineIdentified::key` | `key() -> K` | `key(): K` |  |
| `AffineIdentified::setting` | `setting() -> Setting[K] \| None` | `setting(): Setting<K> \| undefined` |  |
| `AffineIdentified::change_from_standard` | `change_from_standard() -> CoordinateChange` | `changeFromStandard(): CoordinateChange` |  |
| `AffineIdentified::correspondence` | `correspondence() -> list[int]` | `correspondence(): number[]` |  |
| `CartesianGroup` | `class CartesianGroup(Generic[T])` | `class CartesianGroup<T>` | One generic type (rule G), `T` that of the time reversal of its operations, as of `CartesianOp`: a group of a caller (rule Q), magnetic where its operations carry a time-reversal part (decision 4): in TypeScript it holds the crate's prepared group in the WebAssembly module. No equality: the crate has none (decision 11). |
| `CartesianGroup::site_symmetry` | `site_symmetry(direction: FloatArrayLike, *, tolerance: float = EPSILON) -> SiteSymmetry[FloatArray, CartesianOp[T]]` | `siteSymmetry(direction: number[], options?: { tolerance?: number }): SiteSymmetry<number[], CartesianOp<T>>` |  |
| `CartesianGroup::site_symmetry_with` | `site_symmetry(direction, *, tolerance)` | `siteSymmetry(direction, { tolerance })` | **Folded:** into `site_symmetry` (rule O). |
| `CartesianGroup::orbit` | `orbit(direction: FloatArrayLike, *, tolerance: float = EPSILON) -> list[OrbitEntry[FloatArray]]` | `orbit(direction: number[], options?: { tolerance?: number }): OrbitEntry<number[]>[]` |  |
| `CartesianGroup::orbit_with` | `orbit(direction, *, tolerance)` | `orbit(direction, { tolerance })` | **Folded:** into `orbit` (rule O). |
| `CartesianGroup::new` | `CartesianGroup(operations: Sequence[CartesianOp[T]], *, tolerance: float = EPSILON)` | `new CartesianGroup(operations: CartesianOp<T>[], options?: { tolerance?: number })` | `T` that of the operations given (decision 4). |
| `CartesianGroup::new_with` | `CartesianGroup(operations, *, tolerance)` | `new CartesianGroup(operations, { tolerance })` | **Folded:** into `new` (rule O). |
| `CartesianGroup::operations` | `operations() -> list[CartesianOp[T]]` | `operations(): CartesianOp<T>[]` |  |
| `CartesianGroup::exact_operations` | `exact_operations() -> list[CartesianOp[T]]` | `exactOperations(): CartesianOp<T>[]` |  |
| `CartesianGroup::max_deviation` | `max_deviation() -> float` | `maxDeviation(): number` |  |
| `CartesianGroup::operator_deviation` | `operator_deviation() -> float` | `operatorDeviation(): number` |  |
| `CartesianGroup::tolerance` | `tolerance() -> float` | `tolerance(): number` | The tolerance the group was made within, which `pickle` and the JSON form pass to the constructor again (rule R, decision 16). |
| `CartesianGroup::describe_operations` | `describe_operations() -> list[CartesianOperationDescription]` | `describeOperations(): CartesianOperationDescription[]` |  |
| `CartesianGroup::is_centrosymmetric` | `is_centrosymmetric() -> bool` | `isCentrosymmetric(): boolean` |  |
| `CartesianGroup::is_polar` | `is_polar() -> bool` | `isPolar(): boolean` |  |
| `CartesianGroup::is_enantiomorphic` | `is_enantiomorphic() -> bool` | `isEnantiomorphic(): boolean` |  |
| `CartesianGroup::point_group` | `point_group(self: CartesianGroup[None]) -> CartesianIdentified[LinePointGroup] \| CartesianIdentified[PlanePointGroup] \| CartesianIdentified[CrystalClass] \| None; point_group(self: CartesianGroup[bool]) -> CartesianIdentified[MagneticPointGroup] \| None; point_group(self: CartesianGroup[bool \| None]) -> CartesianIdentified[LinePointGroup] \| CartesianIdentified[PlanePointGroup] \| CartesianIdentified[CrystalClass] \| CartesianIdentified[MagneticPointGroup] \| None` | `pointGroup(this: CartesianGroup<undefined>): CartesianIdentified<LinePointGroup> \| CartesianIdentified<PlanePointGroup> \| CartesianIdentified<CrystalClass> \| undefined; pointGroup(this: CartesianGroup<boolean>): CartesianIdentified<MagneticPointGroup> \| undefined; pointGroup(this: CartesianGroup<boolean \| undefined>): CartesianIdentified<LinePointGroup> \| CartesianIdentified<PlanePointGroup> \| CartesianIdentified<CrystalClass> \| CartesianIdentified<MagneticPointGroup> \| undefined` | The key type by N and the time reversal, typed on the receiver (rule G): operations without time reversal identify a point group of their dimension, with time reversal a magnetic point group, of space only (`CartesianGroup<3, Magnetic>`): on the line and in the plane, of which the crate has no magnetic family, `ValueError` (`RangeError`, decision 17); and one for a group whose kind the type does not tell (`CartesianGroup.fromJSON`). |
| `CartesianGroup::tensor_form` | `tensor_form(self: CartesianGroup[None], spec: TensorSpec) -> TensorForm; tensor_form(self: CartesianGroup[bool], spec: MagneticTensorSpec) -> TensorForm` | `tensorForm(this: CartesianGroup<undefined>, spec: TensorSpec): TensorForm; tensorForm(this: CartesianGroup<boolean>, spec: MagneticTensorSpec): TensorForm` | `TensorSpec` of a group without, `MagneticTensorSpec` of one with time reversal (two impl blocks), typed on the receiver (rule G); the other kind is a `TypeError`. No overload for a group whose kind the type does not tell: the argument depends on the kind (decision 3). Of space only (`CartesianGroup<3>`), as `Setting::tensor_form`: raises `ValueError` (`RangeError`) for N ≠ 3 (decision 17). |
| `CartesianGroup::allows_property` | `allows_property(self: CartesianGroup[None], property: TensorProperty) -> bool; allows_property(self: CartesianGroup[bool], property: MagneticTensorProperty) -> bool` | `allowsProperty(this: CartesianGroup<undefined>, property: TensorProperty): boolean; allowsProperty(this: CartesianGroup<boolean>, property: MagneticTensorProperty): boolean` | Of space only, `ValueError` (`RangeError`) for N ≠ 3 (decision 17); the property type by time reversal (two impl blocks), typed on the receiver (rule G); `TypeError` otherwise. No overload for a group whose kind the type does not tell: the argument depends on the kind (decision 3). |
| `CartesianGroup::allowed_properties` | `allowed_properties(self: CartesianGroup[None]) -> list[TensorProperty]; allowed_properties(self: CartesianGroup[bool]) -> list[MagneticTensorProperty]; allowed_properties(self: CartesianGroup[bool \| None]) -> list[TensorProperty] \| list[MagneticTensorProperty]` | `allowedProperties(this: CartesianGroup<undefined>): TensorProperty[]; allowedProperties(this: CartesianGroup<boolean>): MagneticTensorProperty[]; allowedProperties(this: CartesianGroup<boolean \| undefined>): TensorProperty[] \| MagneticTensorProperty[]` | Of space only, `ValueError` (`RangeError`) for N ≠ 3 (decision 17); the property type by time reversal (two impl blocks), typed on the receiver (rule G), and one for a group whose kind the type does not tell (`CartesianGroup.fromJSON`, decision 3). |
| `CartesianOp` | `class CartesianOp(Generic[T])` | `class CartesianOp<T>` | One generic type (rule G): `T` the time reversal, `None` (`undefined`) or `bool` (decision 4). A value class: an operation of a caller. Traits: PartialEq. |
| `CartesianOp::new` | `CartesianOp(matrix: FloatArrayLike, *, time_reversal: bool) -> CartesianOp[bool]; CartesianOp(matrix: FloatArrayLike, *, time_reversal: None = None) -> CartesianOp[None]; CartesianOp(matrix: FloatArrayLike, *, time_reversal: bool \| None = None) -> CartesianOp[bool \| None]` | `new CartesianOp(matrix: number[][], options: { timeReversal: T }): CartesianOp<T>; new CartesianOp(matrix: number[][], options?: { timeReversal?: undefined }): CartesianOp<undefined>; new CartesianOp(matrix: number[][], options: { timeReversal?: T } \| undefined): CartesianOp<T \| undefined>; new CartesianOp<boolean \| undefined>(matrix: number[][], options: { timeReversal?: boolean } \| undefined): CartesianOp<boolean \| undefined>` | `time_reversal` absent: `NonMagnetic`, `T` = `None` (`undefined`); present: `Magnetic`, `T` the type of the value given, `bool`, or `bool \| None` of a value of that type or of an options value whose time reversal is optional (decision 4); TypeScript as `SymOp::new`. |
| `CartesianOp::matrix` | `matrix() -> FloatArray` | `matrix(): number[][]` |  |
| `CartesianOp::time_reversal` | `time_reversal() -> T` | `timeReversal(): T` | `None` (`undefined`) for an operation without time-reversal part, else `bool` (decision 4). |
| `CartesianOp::has_time_reversal` | `has_time_reversal() -> bool` | `hasTimeReversal(): boolean` |  |
| `CartesianOp::describe` | `describe(*, tolerance: float = EPSILON) -> CartesianOperationDescription` | `describe(options?: { tolerance?: number }): CartesianOperationDescription` |  |
| `CartesianOp::describe_with` | `describe(*, tolerance)` | `describe({ tolerance })` | **Folded:** into `describe` (rule O). |
| `CartesianOperationDescription` | `class CartesianOperationDescription` | `interface CartesianOperationDescription` | Fields only (rule R). Traits: PartialEq. |
| `CartesianOperationDescription::kind` | `kind: OperationKind` | `readonly kind: OperationKind` |  |
| `CartesianOperationDescription::n` | `n: int` | `readonly n: number` |  |
| `CartesianOperationDescription::axis` | `axis: FloatArray \| None` | `readonly axis: number[] \| undefined` |  |
| `CartesianOperationDescription::sense` | `sense: Sense \| None` | `readonly sense: Sense \| undefined` |  |
| `CartesianOperationDescription::has_time_reversal` | `has_time_reversal: bool` | `readonly hasTimeReversal: boolean` |  |
| `CartesianIdentified` | `class CartesianIdentified(Generic[K])` | `class CartesianIdentified<K>` | One generic type (rule G), `K` covariant; a result value with methods. Traits: PartialEq. |
| `CartesianIdentified::key` | `key() -> K` | `key(): K` |  |
| `CartesianIdentified::setting` | `setting() -> Setting[K] \| None` | `setting(): Setting<K> \| undefined` |  |
| `CartesianIdentified::orientation` | `orientation() -> FloatArray` | `orientation(): number[][]` |  |
| `CartesianIdentified::correspondence` | `correspondence() -> list[int]` | `correspondence(): number[]` |  |
| `OrthogonalMatrix` | `class OrthogonalMatrix` | `class OrthogonalMatrix` | A checked input of `Tensor.rotated`, checked within a tolerance when it is made: in TypeScript it holds the crate's value in the WebAssembly module (rule Q). Traits: PartialEq. |
| `OrthogonalMatrix::new` | `OrthogonalMatrix(matrix: FloatArrayLike, *, tolerance: float = EPSILON)` | `new OrthogonalMatrix(matrix: number[][], options?: { tolerance?: number })` |  |
| `OrthogonalMatrix::new_with` | `OrthogonalMatrix(matrix, *, tolerance)` | `new OrthogonalMatrix(matrix, { tolerance })` | **Folded:** into `new` (rule O). |
| `OrthogonalMatrix::matrix` | `matrix() -> FloatArray` | `matrix(): number[][]` |  |
| `OrthogonalMatrix::is_proper` | `is_proper() -> bool` | `isProper(): boolean` |  |

## Tensors

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `Tensor` | `class Tensor` | `class Tensor` | Checked within a tolerance when it is made: in TypeScript it holds the crate's value in the WebAssembly module, released by the garbage collector (rule Q). Traits: PartialEq. |
| `Tensor::new` | `Tensor(spec: TensorSpec, components: FloatArrayLike, *, dimension: int \| None = None, tolerance: float = EPSILON)` | `new Tensor(spec: TensorSpec, components: number[], options?: { dimension?: number; tolerance?: number })` | `N` the dimension whose Nⁿ the number of components is; `dimension` where the components do not give it, a tensor of rank 0 having one component in every dimension (decision 2). |
| `Tensor::new_with` | `Tensor(spec, components, *, tolerance)` | `new Tensor(spec, components, { tolerance })` | **Folded:** into `new` (rule O). |
| `Tensor::spec` | `spec() -> TensorSpec` | `spec(): TensorSpec` |  |
| `Tensor::components` | `components() -> list[float]` | `components(): number[]` |  |
| `Tensor::rotated` | `rotated(matrix: OrthogonalMatrix) -> Tensor` | `rotated(matrix: OrthogonalMatrix): Tensor` |  |
| `Tensor::to_voigt` | `to_voigt(factors: Sequence[VoigtFactor]) -> FloatArray` | `toVoigt(factors: VoigtFactor[]): number[] \| number[][]` | Of space (`Tensor<3>`): `ValueError` (`RangeError`) for N ≠ 3 (decision 17); the result a `Voigt` array (decision 9). |
| `Tensor::read_voigt` | `static read_voigt(spec: TensorSpec, voigt: FloatArrayLike, factors: Sequence[VoigtFactor], *, tolerance: float = EPSILON) -> Tensor` | `static readVoigt(spec: TensorSpec, voigt: number[] \| number[][], factors: VoigtFactor[], options?: { tolerance?: number }): Tensor` | Of space (`Tensor<3>`). |
| `Tensor::read_voigt_with` | `read_voigt(spec, voigt, factors, *, tolerance)` | `readVoigt(spec, voigt, factors, { tolerance })` | **Folded:** into `read_voigt` (rule O). |
| `TensorForm` | `class TensorForm` | `class TensorForm` | A result value with methods (rule R). Traits: PartialEq. |
| `TensorForm::rank` | `rank() -> TensorRank` | `rank(): TensorRank` |  |
| `TensorForm::basis` | `basis() -> FloatArray` | `basis(): number[][]` | 2-D: one row per parameter. |
| `TensorForm::parameters` | `parameters() -> list[list[int]]` | `parameters(): number[][]` |  |
| `TensorForm::relations` | `relations() -> FloatArray` | `relations(): number[][]` | 2-D. |
| `TensorForm::component_classes` | `component_classes() -> list[ComponentClass]` | `componentClasses(): ComponentClass[]` |  |
| `ComponentClass` | `class ComponentClass` | `class ComponentClass` | A result value with methods (rule R). Traits: PartialEq. |
| `ComponentClass::components` | `components() -> list[list[int]]` | `components(): number[][]` |  |
| `ComponentClass::factors` | `factors() -> FloatArray` | `factors(): number[]` |  |
| `ComponentClass::is_independent` | `is_independent() -> bool` | `isIndependent(): boolean` |  |
| `ComponentClass::terms` | `terms() -> list[tuple[int, float]]` | `terms(): [number, number][]` |  |
| `TensorSpec` | `class TensorSpec` | `class TensorSpec` | A value class. Traits: Eq, Hash. |
| `TensorSpec::new` | `TensorSpec(rank: TensorRank, kind: TensorKind, intrinsic_symmetry: IntrinsicSymmetry)` | `new TensorSpec(rank: TensorRank, kind: TensorKind, intrinsicSymmetry: IntrinsicSymmetry)` |  |
| `TensorSpec::rank` | `rank() -> TensorRank` | `rank(): TensorRank` |  |
| `TensorSpec::kind` | `kind() -> TensorKind` | `kind(): TensorKind` |  |
| `TensorSpec::intrinsic_symmetry` | `intrinsic_symmetry() -> IntrinsicSymmetry` | `intrinsicSymmetry(): IntrinsicSymmetry` |  |
| `MagneticTensorSpec` | `class MagneticTensorSpec` | `class MagneticTensorSpec` | A value class. Traits: Eq, Hash. |
| `MagneticTensorSpec::new` | `MagneticTensorSpec(spec: TensorSpec, time_parity: TimeParity); MagneticTensorSpec(spec: TensorSpec)` | `new MagneticTensorSpec(spec: TensorSpec, timeParity: TimeParity)` | Python: the constructor also makes the time-even specification of `spec` alone (`From<TensorSpec>`), its second signature; a time parity `None` is refused. |
| `MagneticTensorSpec::spec` | `spec() -> TensorSpec` | `spec(): TensorSpec` |  |
| `MagneticTensorSpec::time_parity` | `time_parity() -> TimeParity` | `timeParity(): TimeParity` |  |
| `impl From<TensorSpec> for MagneticTensorSpec` | `MagneticTensorSpec(spec: TensorSpec)` | `static from(spec: TensorSpec): MagneticTensorSpec` | Rule C: the time-even specification. Python: the second signature of the constructor of `new`, without a time parity. |
| `TensorKind` | `class TensorKind(enum.Enum)` | `type TensorKind = 'Polar' \| 'Axial'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `TensorKind::ALL` | `list(TensorKind)` | `TensorKind.ALL: TensorKind[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `TensorRank` | `class TensorRank(enum.Enum)` | `type TensorRank = 'Zero' \| 'One' \| 'Two' \| 'Three' \| 'Four'` | Rule E. Traits: Eq, Hash, Ord. |
| `TensorRank::ALL` | `list(TensorRank)` | `TensorRank.ALL: TensorRank[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `TensorRank::number` | `number() -> int` | `TensorRank.number(x: TensorRank): number` | TypeScript: a function of the namespace of the union (rule E). |
| `impl TryFrom<usize> for TensorRank` | `TensorRank(indices: int)` | `TensorRank.from(indices: number): TensorRank` | Rule C. Python: the enum made from the number of indices (`_missing_`). TypeScript: a function of the namespace of the union (rule E). |
| `IntrinsicSymmetry` | `class IntrinsicSymmetry(enum.Enum)` | `type IntrinsicSymmetry = 'General' \| 'SymmetricFirstPair' \| 'SymmetricLastPair' \| 'TotallySymmetric' \| 'Antisymmetric' \| 'SymmetricPairs' \| 'SymmetricPairsExchangeable'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `IntrinsicSymmetry::ALL` | `list(IntrinsicSymmetry)` | `IntrinsicSymmetry.ALL: IntrinsicSymmetry[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `IntrinsicSymmetry::applies_at` | `applies_at(rank: TensorRank) -> bool` | `IntrinsicSymmetry.appliesAt(x: IntrinsicSymmetry, rank: TensorRank): boolean` | TypeScript: a function of the namespace of the union (rule E). |
| `TimeParity` | `class TimeParity(enum.Enum)` | `type TimeParity = 'Even' \| 'Odd'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `TimeParity::ALL` | `list(TimeParity)` | `TimeParity.ALL: TimeParity[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `TensorProperty` | `class TensorProperty(enum.Enum)` | `type TensorProperty = 'Pyroelectric' \| 'Ferroaxial' \| 'Gyrotropic' \| 'Piezoelectric'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `TensorProperty::ALL` | `list(TensorProperty)` | `TensorProperty.ALL: TensorProperty[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `TensorProperty::spec` | `spec() -> TensorSpec` | `TensorProperty.spec(x: TensorProperty): TensorSpec` | TypeScript: a function of the namespace of the union (rule E). |
| `MagneticTensorProperty` | `class MagneticTensorProperty(enum.Enum)` | `type MagneticTensorProperty = 'Pyroelectric' \| 'Ferroaxial' \| 'Gyrotropic' \| 'Piezoelectric' \| 'Ferrotoroidic' \| 'Ferromagnetic' \| 'Magnetoelectric' \| 'Piezomagnetic'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `MagneticTensorProperty::ALL` | `list(MagneticTensorProperty)` | `MagneticTensorProperty.ALL: MagneticTensorProperty[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `MagneticTensorProperty::voigt_factors` | `voigt_factors() -> list[VoigtFactor] \| None` | `MagneticTensorProperty.voigtFactors(x: MagneticTensorProperty): VoigtFactor[] \| undefined` | TypeScript: a function of the namespace of the union (rule E). |
| `MagneticTensorProperty::spec` | `spec() -> MagneticTensorSpec` | `MagneticTensorProperty.spec(x: MagneticTensorProperty): MagneticTensorSpec` | TypeScript: a function of the namespace of the union (rule E). |
| `impl From<TensorProperty> for MagneticTensorProperty` | `MagneticTensorProperty(property: TensorProperty)` | — | **Excluded:** TypeScript: the union of `TensorProperty` is part of that of `MagneticTensorProperty`, so that no conversion is needed. |
| `Voigt` | `FloatArray` | `number[] \| number[][]` | **Array:** an array of rule N, a data enum whose variants are told apart by their shape (decision 9): `Vector` (6,), `ThreeBySix` (3, 6), `SixByThree` (6, 3), `SixBySix` (6, 6). |
| `VoigtFactor` | `class VoigtFactor(enum.Enum)` | `type VoigtFactor = 'One' \| 'Two'` | Rule E. Traits: Eq, Hash. |
| `VoigtFactor::ALL` | `list(VoigtFactor)` | `VoigtFactor.ALL: VoigtFactor[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `VoigtFactor::factor` | `factor() -> float` | `VoigtFactor.factor(x: VoigtFactor): number` | TypeScript: a function of the namespace of the union (rule E). |

## Module `lattices`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `lattices` | `module symcrys.lattices` | `symcrys` | The module of the lattices, the second building block beside the point groups; TypeScript exports it flat from `symcrys` (decision 1). |
| `lattices::AxialSystem` | `class AxialSystem(enum.Enum)` | `type AxialSystem = 'Hexagonal' \| 'Rhombohedral'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `lattices::AxialSystem::ALL` | `list(AxialSystem)` | `AxialSystem.ALL: AxialSystem[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::BodyCentredTetragonalCell` | `class BodyCentredTetragonalCell(enum.Enum)` | `type BodyCentredTetragonalCell = 'Conventional' \| 'F1' \| 'F2' \| 'Primitive'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::BodyCentredTetragonalCell::ALL` | `list(BodyCentredTetragonalCell)` | `BodyCentredTetragonalCell.ALL: BodyCentredTetragonalCell[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::BravaisLattice` | `class BravaisLattice(enum.Enum)` | `type BravaisLattice = 'AP' \| 'MP' \| 'MS' \| …` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `lattices::BravaisLattice::ALL` | `list(BravaisLattice)` | `BravaisLattice.ALL: BravaisLattice[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::BravaisLattice::symbol` | `symbol() -> str` | `BravaisLattice.symbol(x: BravaisLattice): string` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::BravaisLattice::is_centred` | `is_centred() -> bool` | `BravaisLattice.isCentred(x: BravaisLattice): boolean` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::BravaisLattice::conventional_cell` | `conventional_cell() -> LatticeCell` | `BravaisLattice.conventionalCell(x: BravaisLattice): LatticeCell` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::CellAngle` | `class CellAngle(enum.Enum)` | `type CellAngle = 'Alpha' \| 'Beta' \| 'Gamma'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `lattices::CellAngle::ALL` | `list(CellAngle)` | `CellAngle.ALL: CellAngle[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::CellAngle::symbol` | `symbol() -> str` | `CellAngle.symbol(x: CellAngle): string` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::CellAngles` | `class CellAngles` | `class CellAngles` | Fields and a method. Made of its fields, as the crate's struct: Python `CellAngles(alpha, beta, gamma)`; TypeScript, of the object of its fields (decision 21), `new CellAngles({ alpha, beta, gamma })`. Traits: PartialEq. |
| `lattices::CellAngles::alpha` | `alpha: float` | `readonly alpha: number` |  |
| `lattices::CellAngles::beta` | `beta: float` | `readonly beta: number` |  |
| `lattices::CellAngles::gamma` | `gamma: float` | `readonly gamma: number` |  |
| `lattices::CellAngles::is_cell` | `is_cell() -> bool` | `isCell(): boolean` |  |
| `lattices::CellChoice` | `class CellChoice(enum.Enum)` | `type CellChoice = 'One' \| 'Two' \| 'Three'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::CellChoice::ALL` | `list(CellChoice)` | `CellChoice.ALL: CellChoice[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::CellChoice::number` | `number() -> int` | `CellChoice.number(x: CellChoice): number` | TypeScript: a function of the namespace of the union (rule E). |
| `impl TryFrom<u8> for lattices::CellChoice` | `CellChoice(number: int)` | `CellChoice.from(n: number): CellChoice` | Rule C. A number of 0 to 255 that is no cell choice is the crate's `InvalidInput`; one beyond, which the crate does not read, a refusal of the range by the binding, `ValueError` (`RangeError`), whose text names the cell choices, 1, 2 and 3, as the crate's does. |
| `lattices::CellParameter` | `class CellParameter(enum.Enum)` | `type CellParameter = 'A' \| 'B' \| 'C' \| 'Alpha' \| 'Beta' \| 'Gamma'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `lattices::CellParameter::ALL` | `list(CellParameter)` | `CellParameter.ALL: CellParameter[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::CellParameter::symbol` | `symbol() -> str` | `CellParameter.symbol(x: CellParameter): string` | TypeScript: a function of the namespace of the union (rule E). |
| `impl From<lattices::CellAngle> for lattices::CellParameter` | `CellParameter(angle: CellAngle)` | — | **Excluded:** TypeScript: the union of `CellAngle` is part of that of `CellParameter`, so that no conversion is needed. |
| `lattices::CellParameters` | `class CellParameters` | `class CellParameters` | Fields and methods. Made of its fields, as the crate's struct: Python `CellParameters(a, b, c, alpha, beta, gamma)`; TypeScript, of the object of its fields (decision 21), `new CellParameters({ a, b, c, alpha, beta, gamma })`. Traits: PartialEq. |
| `lattices::CellParameters::a` | `a: float` | `readonly a: number` |  |
| `lattices::CellParameters::b` | `b: float` | `readonly b: number` |  |
| `lattices::CellParameters::c` | `c: float` | `readonly c: number` |  |
| `lattices::CellParameters::alpha` | `alpha: float` | `readonly alpha: number` |  |
| `lattices::CellParameters::beta` | `beta: float` | `readonly beta: number` |  |
| `lattices::CellParameters::gamma` | `gamma: float` | `readonly gamma: number` |  |
| `lattices::CellParameters::lattice_basis` | `lattice_basis() -> LatticeBasis` | `latticeBasis(): LatticeBasis` |  |
| `lattices::CellParameters::angles` | `angles() -> CellAngles` | `angles(): CellAngles` |  |
| `lattices::CellRestrictions` | `class CellRestrictions` | `interface CellRestrictions` | Fields only. Traits: PartialEq. |
| `lattices::CellRestrictions::parameters` | `parameters: list[CellParameter]` | `readonly parameters: CellParameter[]` |  |
| `lattices::CellRestrictions::equal_parameters` | `equal_parameters: list[list[CellParameter]]` | `readonly equalParameters: CellParameter[][]` |  |
| `lattices::CellRestrictions::fixed_angles` | `fixed_angles: list[tuple[CellAngle, float]]` | `readonly fixedAngles: [CellAngle, number][]` |  |
| `lattices::CellRestrictions::non_acute_angles` | `non_acute_angles: list[CellAngle]` | `readonly nonAcuteAngles: CellAngle[]` |  |
| `lattices::CentredCubicCell` | `class CentredCubicCell(enum.Enum)` | `type CentredCubicCell = 'Conventional' \| 'Primitive'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::CentredCubicCell::ALL` | `list(CentredCubicCell)` | `CentredCubicCell.ALL: CentredCubicCell[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::CentredOrthorhombicCell` | `class CentredOrthorhombicCell` | `type CentredOrthorhombicCell = { kind: … } \| …` | Data enum (rule D). Traits: Eq, Hash, Default. |
| `lattices::CentredOrthorhombicCell::Conventional` | `CentredOrthorhombicCell.Conventional(orthorhombic_setting: OrthorhombicSetting)` | `{ kind: 'Conventional'; orthorhombicSetting: OrthorhombicSetting }` | A variant (rule D). |
| `lattices::CentredOrthorhombicCell::Primitive` | `CentredOrthorhombicCell.Primitive()` | `{ kind: 'Primitive' }` | A variant (rule D). |
| `lattices::HexagonalCell` | `class HexagonalCell(enum.Enum)` | `type HexagonalCell = 'Conventional' \| 'C1' \| 'C2' \| …` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::HexagonalCell::ALL` | `list(HexagonalCell)` | `HexagonalCell.ALL: HexagonalCell[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::LatticeBasis` | `class LatticeBasis` | `class LatticeBasis` | A value of which questions are asked (rule Q); its data plain. Traits: PartialEq. |
| `lattices::LatticeBasis::operations_in_bravais_group` | `operations_in_bravais_group(operations: Sequence[PointOp] \| Sequence[PointOp[bool]], *, tolerance: float = EPSILON) -> list[int]` | `operationsInBravaisGroup(operations: PointOp[], options?: { tolerance?: number }): number[]; operationsInBravaisGroup(operations: PointOp[] \| PointOp<boolean>[], options?: { tolerance?: number }): number[]` | TypeScript: the first signature, of the plain kind, types a list made where it is passed. |
| `lattices::LatticeBasis::operations_in_bravais_group_with` | `operations_in_bravais_group(operations, *, tolerance)` | `operationsInBravaisGroup(operations, { tolerance })` | **Folded:** into `operations_in_bravais_group` (rule O). |
| `lattices::LatticeBasis::new` | `LatticeBasis(basis: FloatArrayLike)` | `new LatticeBasis(basis: number[][])` |  |
| `lattices::LatticeBasis::basis` | `basis() -> FloatArray` | `basis(): number[][]` |  |
| `lattices::LatticeBasis::metric` | `metric() -> FloatArray` | `metric(): number[][]` |  |
| `lattices::LatticeBasis::volume` | `volume() -> float` | `volume(): number` |  |
| `lattices::LatticeBasis::reciprocal` | `reciprocal() -> FloatArray` | `reciprocal(): number[][]` |  |
| `lattices::LatticeBasis::direction` | `direction(uvw: DirectVector) -> FloatArray` | `direction(uvw: DirectVector): number[]` | One signature, the result being floating point for every kind of argument (rule S). |
| `lattices::LatticeBasis::face_normal` | `face_normal(hkl: ReciprocalVector) -> FloatArray` | `faceNormal(hkl: ReciprocalVector): number[]` | As `direction`. |
| `lattices::LatticeBasis::direct_coefficients` | `direct_coefficients(vector: FloatArrayLike) -> FloatArray` | `directCoefficients(vector: number[]): number[]` |  |
| `lattices::LatticeBasis::reciprocal_coefficients` | `reciprocal_coefficients(vector: FloatArrayLike) -> FloatArray` | `reciprocalCoefficients(vector: number[]): number[]` |  |
| `lattices::LatticeBasis::angle_between_directions` | `angle_between_directions(u: DirectVector, v: DirectVector) -> float` | `angleBetweenDirections(u: DirectVector, v: DirectVector): number` | Each argument of its own kind, as in the crate. |
| `lattices::LatticeBasis::angle_between_faces` | `angle_between_faces(h1: ReciprocalVector, h2: ReciprocalVector) -> float` | `angleBetweenFaces(h1: ReciprocalVector, h2: ReciprocalVector): number` | As `angle_between_directions`. |
| `lattices::LatticeBasis::parameters` | `parameters() -> CellParameters \| PlaneCellParameters` | `parameters(): CellParameters \| PlaneCellParameters` | Of space (`CellParameters`) and the plane (`PlaneCellParameters`); raises `ValueError` (`RangeError`) for N = 1 (decision 17). |
| `impl TryFrom<lattices::CellParameters> for lattices::LatticeBasis` | `CellParameters.lattice_basis()` | `CellParameters.latticeBasis()` | **Folded:** into `CellParameters::lattice_basis`, the same conversion; no second name (rule C). |
| `impl TryFrom<lattices::PlaneCellParameters> for lattices::LatticeBasis` | `PlaneCellParameters.lattice_basis()` | `PlaneCellParameters.latticeBasis()` | **Folded:** into `PlaneCellParameters::lattice_basis`, the same conversion; no second name (rule C). |
| `lattices::LatticeCell` | `class LatticeCell` | `type LatticeCell = { kind: … } \| …` | Data enum (rule D); its methods are, in TypeScript, functions of a namespace of the same name (rule E). Traits: Eq, Hash. |
| `lattices::LatticeCell::lattice` | `lattice() -> BravaisLattice` | `LatticeCell.lattice(x: LatticeCell): BravaisLattice` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::LatticeCell::basis` | `basis() -> FractionArray` | `LatticeCell.basis(x: LatticeCell): Rational[][]` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::LatticeCell::change_to` | `change_to(to: LatticeCell) -> CoordinateChange` | `LatticeCell.changeTo(x: LatticeCell, to: LatticeCell): CoordinateChange` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::LatticeCell::AP` | `LatticeCell.AP()` | `{ kind: 'AP' }` | A variant (rule D). |
| `lattices::LatticeCell::MP` | `LatticeCell.MP(monoclinic_cell: MonoclinicCell)` | `{ kind: 'MP'; monoclinicCell: MonoclinicCell }` | A variant (rule D). |
| `lattices::LatticeCell::MS` | `LatticeCell.MS(monoclinic_cell: MonoclinicCell)` | `{ kind: 'MS'; monoclinicCell: MonoclinicCell }` | A variant (rule D). |
| `lattices::LatticeCell::OP` | `LatticeCell.OP(orthorhombic_setting: OrthorhombicSetting)` | `{ kind: 'OP'; orthorhombicSetting: OrthorhombicSetting }` | A variant (rule D). |
| `lattices::LatticeCell::OS` | `LatticeCell.OS(orthorhombic_setting: OrthorhombicSetting)` | `{ kind: 'OS'; orthorhombicSetting: OrthorhombicSetting }` | A variant (rule D). |
| `lattices::LatticeCell::OI` | `LatticeCell.OI(centred_orthorhombic_cell: CentredOrthorhombicCell)` | `{ kind: 'OI'; centredOrthorhombicCell: CentredOrthorhombicCell }` | A variant (rule D). |
| `lattices::LatticeCell::OF` | `LatticeCell.OF(centred_orthorhombic_cell: CentredOrthorhombicCell)` | `{ kind: 'OF'; centredOrthorhombicCell: CentredOrthorhombicCell }` | A variant (rule D). |
| `lattices::LatticeCell::TP` | `LatticeCell.TP(primitive_tetragonal_cell: PrimitiveTetragonalCell)` | `{ kind: 'TP'; primitiveTetragonalCell: PrimitiveTetragonalCell }` | A variant (rule D). |
| `lattices::LatticeCell::TI` | `LatticeCell.TI(body_centred_tetragonal_cell: BodyCentredTetragonalCell)` | `{ kind: 'TI'; bodyCentredTetragonalCell: BodyCentredTetragonalCell }` | A variant (rule D). |
| `lattices::LatticeCell::HP` | `LatticeCell.HP(hexagonal_cell: HexagonalCell)` | `{ kind: 'HP'; hexagonalCell: HexagonalCell }` | A variant (rule D). |
| `lattices::LatticeCell::HR` | `LatticeCell.HR(rhombohedral_cell: RhombohedralCell)` | `{ kind: 'HR'; rhombohedralCell: RhombohedralCell }` | A variant (rule D). |
| `lattices::LatticeCell::CP` | `LatticeCell.CP()` | `{ kind: 'CP' }` | A variant (rule D). |
| `lattices::LatticeCell::CI` | `LatticeCell.CI(centred_cubic_cell: CentredCubicCell)` | `{ kind: 'CI'; centredCubicCell: CentredCubicCell }` | A variant (rule D). |
| `lattices::LatticeCell::CF` | `LatticeCell.CF(centred_cubic_cell: CentredCubicCell)` | `{ kind: 'CF'; centredCubicCell: CentredCubicCell }` | A variant (rule D). |
| `lattices::LatticeSystem` | `class LatticeSystem(enum.Enum)` | `type LatticeSystem = 'Triclinic' \| 'Monoclinic' \| 'Orthorhombic' \| 'Tetragonal' \| 'Hexagonal' \| 'Rhombohedral' \| 'Cubic'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `lattices::LatticeSystem::ALL` | `list(LatticeSystem)` | `LatticeSystem.ALL: LatticeSystem[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::LatticeSystem::bravais_lattices` | `bravais_lattices() -> list[BravaisLattice]` | `LatticeSystem.bravaisLattices(x: LatticeSystem): BravaisLattice[]` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::LatticeSystem::holohedry` | `holohedry() -> CrystalClass` | `LatticeSystem.holohedry(x: LatticeSystem): CrystalClass` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::MonoclinicCell` | `class MonoclinicCell` | `interface MonoclinicCell` | Fields only. Python: made of its fields, as the crate's struct, `MonoclinicCell(unique_axis, cell_choice)`, a field of a variant of `LatticeCell`. Traits: Eq, Hash, Default. |
| `lattices::MonoclinicCell::unique_axis` | `unique_axis: UniqueAxis` | `readonly uniqueAxis: UniqueAxis` |  |
| `lattices::MonoclinicCell::cell_choice` | `cell_choice: CellChoice` | `readonly cellChoice: CellChoice` |  |
| `lattices::OrthorhombicSetting` | `class OrthorhombicSetting(enum.Enum)` | `type OrthorhombicSetting = 'Abc' \| 'BaMinusC' \| 'Cab' \| 'MinusCba' \| 'Bca' \| 'AMinusCb'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::OrthorhombicSetting::ALL` | `list(OrthorhombicSetting)` | `OrthorhombicSetting.ALL: OrthorhombicSetting[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::OrthorhombicSetting::basis` | `basis() -> IntArray` | `OrthorhombicSetting.basis(x: OrthorhombicSetting): number[][]` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::OrthorhombicSetting::symbol` | `symbol() -> str` | `OrthorhombicSetting.symbol(x: OrthorhombicSetting): string` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::PlaneBravaisLattice` | `class PlaneBravaisLattice(enum.Enum)` | `type PlaneBravaisLattice = 'Mp' \| 'Op' \| 'Oc' \| 'Tp' \| 'Hp'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `lattices::PlaneBravaisLattice::ALL` | `list(PlaneBravaisLattice)` | `PlaneBravaisLattice.ALL: PlaneBravaisLattice[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::PlaneBravaisLattice::symbol` | `symbol() -> str` | `PlaneBravaisLattice.symbol(x: PlaneBravaisLattice): string` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::PlaneBravaisLattice::is_centred` | `is_centred() -> bool` | `PlaneBravaisLattice.isCentred(x: PlaneBravaisLattice): boolean` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::PlaneCellParameters` | `class PlaneCellParameters` | `class PlaneCellParameters` | Fields and a method. Made of its fields, as the crate's struct: Python `PlaneCellParameters(a, b, gamma)`; TypeScript, of the object of its fields (decision 21), `new PlaneCellParameters({ a, b, gamma })`. Traits: PartialEq. |
| `lattices::PlaneCellParameters::a` | `a: float` | `readonly a: number` |  |
| `lattices::PlaneCellParameters::b` | `b: float` | `readonly b: number` |  |
| `lattices::PlaneCellParameters::gamma` | `gamma: float` | `readonly gamma: number` |  |
| `lattices::PlaneCellParameters::lattice_basis` | `lattice_basis() -> LatticeBasis` | `latticeBasis(): LatticeBasis` |  |
| `lattices::PlaneLatticeSystem` | `class PlaneLatticeSystem(enum.Enum)` | `type PlaneLatticeSystem = 'Oblique' \| 'Rectangular' \| 'Square' \| 'Hexagonal'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `lattices::PlaneLatticeSystem::ALL` | `list(PlaneLatticeSystem)` | `PlaneLatticeSystem.ALL: PlaneLatticeSystem[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::PlaneLatticeSystem::bravais_lattices` | `bravais_lattices() -> list[PlaneBravaisLattice]` | `PlaneLatticeSystem.bravaisLattices(x: PlaneLatticeSystem): PlaneBravaisLattice[]` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::PlaneLatticeSystem::holohedry` | `holohedry() -> PlanePointGroup` | `PlaneLatticeSystem.holohedry(x: PlaneLatticeSystem): PlanePointGroup` | TypeScript: a function of the namespace of the union (rule E). |
| `lattices::PrimitiveTetragonalCell` | `class PrimitiveTetragonalCell(enum.Enum)` | `type PrimitiveTetragonalCell = 'Conventional' \| 'C1' \| 'C2'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::PrimitiveTetragonalCell::ALL` | `list(PrimitiveTetragonalCell)` | `PrimitiveTetragonalCell.ALL: PrimitiveTetragonalCell[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::RhombohedralCell` | `class RhombohedralCell` | `type RhombohedralCell = { kind: … } \| …` | Data enum (rule D). Traits: Eq, Hash, Default. |
| `lattices::RhombohedralCell::Rhombohedral` | `RhombohedralCell.Rhombohedral()` | `{ kind: 'Rhombohedral' }` | A variant (rule D). |
| `lattices::RhombohedralCell::Hexagonal` | `RhombohedralCell.Hexagonal(triple_hexagonal_cell: TripleHexagonalCell, rhombohedral_setting: RhombohedralSetting)` | `{ kind: 'Hexagonal'; tripleHexagonalCell: TripleHexagonalCell; rhombohedralSetting: RhombohedralSetting }` | A variant (rule D). |
| `lattices::RhombohedralCell::C1` | `RhombohedralCell.C1()` | `{ kind: 'C1' }` | A variant (rule D). |
| `lattices::RhombohedralCell::C2` | `RhombohedralCell.C2()` | `{ kind: 'C2' }` | A variant (rule D). |
| `lattices::RhombohedralCell::C3` | `RhombohedralCell.C3()` | `{ kind: 'C3' }` | A variant (rule D). |
| `lattices::RhombohedralCell::A1` | `RhombohedralCell.A1()` | `{ kind: 'A1' }` | A variant (rule D). |
| `lattices::RhombohedralCell::A2` | `RhombohedralCell.A2()` | `{ kind: 'A2' }` | A variant (rule D). |
| `lattices::RhombohedralCell::A3` | `RhombohedralCell.A3()` | `{ kind: 'A3' }` | A variant (rule D). |
| `lattices::RhombohedralSetting` | `class RhombohedralSetting(enum.Enum)` | `type RhombohedralSetting = 'Obverse' \| 'Reverse'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::RhombohedralSetting::ALL` | `list(RhombohedralSetting)` | `RhombohedralSetting.ALL: RhombohedralSetting[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::TripleHexagonalCell` | `class TripleHexagonalCell(enum.Enum)` | `type TripleHexagonalCell = 'R1' \| 'R2' \| 'R3'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::TripleHexagonalCell::ALL` | `list(TripleHexagonalCell)` | `TripleHexagonalCell.ALL: TripleHexagonalCell[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::UniqueAxis` | `class UniqueAxis(enum.Enum)` | `type UniqueAxis = 'A' \| 'B' \| 'C'` | Rule E. Traits: Display, FromStr, Eq, Hash, Default. |
| `lattices::UniqueAxis::ALL` | `list(UniqueAxis)` | `UniqueAxis.ALL: UniqueAxis[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `lattices::UniqueAxis::letter` | `letter() -> str` | `UniqueAxis.letter(x: UniqueAxis): string` | TypeScript: a function of the namespace of the union (rule E). |

## Module `crystal_classes`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `crystal_classes` | `module symcrys.crystal_classes` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `crystal_classes::AxesChoice` | — | — | **Excluded:** the choices of a `SettingQuery` of CC and MPG, which are keywords (options) of `setting_with`; no member is public. |
| `crystal_classes::CrystalClass` | `class CrystalClass(enum.Enum)` | `class CrystalClass` | A key (rule K): 32 members named as the variants, made from the symbol; TypeScript `CrystalClass.of(symbol: string)`, `toString(): CrystalClassSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `crystal_classes::CrystalClass::symbol` | `symbol() -> str` | `symbol(): CrystalClassSymbol` | The text that `Display` writes, the value of the member in Python. |
| `crystal_classes::CrystalClass::schoenflies_symbol` | `schoenflies_symbol() -> str` | `schoenfliesSymbol(): string` |  |
| `crystal_classes::CrystalClass::shubnikov_symbol` | `shubnikov_symbol() -> str` | `shubnikovSymbol(): string` |  |
| `crystal_classes::CrystalClass::allows_property` | `allows_property(property: TensorProperty) -> bool` | `allowsProperty(property: TensorProperty): boolean` |  |
| `crystal_classes::CrystalClass::allowed_properties` | `allowed_properties() -> list[TensorProperty]` | `allowedProperties(): TensorProperty[]` |  |
| `crystal_classes::CrystalClass::settings` | `settings() -> list[Setting[CrystalClass]]` | `settings(): Setting<CrystalClass>[]` |  |
| `crystal_classes::CrystalClass::standard_setting` | `standard_setting() -> Setting[CrystalClass]` | `standardSetting(): Setting<CrystalClass>` |  |
| `crystal_classes::CrystalClass::setting` | `setting(number: int) -> Setting[CrystalClass]` | `setting(number: number): Setting<CrystalClass>` |  |
| `crystal_classes::CrystalClass::setting_with` | `setting_with(*, symbol: str \| None = None, axes: AxialSystem \| None = None, unique_axis: UniqueAxis \| None = None) -> Setting[CrystalClass]` | `settingWith(query?: { symbol?: string; axes?: AxialSystem; uniqueAxis?: UniqueAxis }): Setting<CrystalClass>` | The query as keywords (options), the criteria of the family only (rule K). |
| `crystal_classes::CrystalClass::order` | `order() -> int` | `order(): number` |  |
| `crystal_classes::CrystalClass::crystal_system` | `crystal_system() -> CrystalSystem` | `crystalSystem(): CrystalSystem` |  |
| `crystal_classes::CrystalClass::lattice_systems` | `lattice_systems() -> list[LatticeSystem]` | `latticeSystems(): LatticeSystem[]` |  |
| `crystal_classes::CrystalClass::is_centrosymmetric` | `is_centrosymmetric() -> bool` | `isCentrosymmetric(): boolean` |  |
| `crystal_classes::CrystalClass::is_polar` | `is_polar() -> bool` | `isPolar(): boolean` |  |
| `crystal_classes::CrystalClass::is_enantiomorphic` | `is_enantiomorphic() -> bool` | `isEnantiomorphic(): boolean` |  |
| `crystal_classes::CrystalClass::laue_class` | `laue_class() -> CrystalClass` | `laueClass(): CrystalClass` |  |
| `crystal_classes::CrystalFamily` | `class CrystalFamily(enum.Enum)` | `type CrystalFamily = 'Triclinic' \| 'Monoclinic' \| 'Orthorhombic' \| 'Tetragonal' \| 'Hexagonal' \| 'Cubic'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `crystal_classes::CrystalFamily::ALL` | `list(CrystalFamily)` | `CrystalFamily.ALL: CrystalFamily[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `crystal_classes::CrystalFamily::symbol` | `symbol() -> str` | `CrystalFamily.symbol(x: CrystalFamily): string` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalFormType` | `class CrystalFormType(enum.Enum)` | `type CrystalFormType = 'Pedion' \| 'Pinacoid' \| 'Sphenoid' \| …` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `crystal_classes::CrystalFormType::ALL` | `list(CrystalFormType)` | `CrystalFormType.ALL: CrystalFormType[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `crystal_classes::CrystalFormType::names` | `names() -> list[str]` | `CrystalFormType.names(x: CrystalFormType): string[]` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalFormType::faces` | `faces() -> int` | `CrystalFormType.faces(x: CrystalFormType): number` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalFormType::eigensymmetry` | `eigensymmetry() -> Eigensymmetry` | `CrystalFormType.eigensymmetry(x: CrystalFormType): Eigensymmetry` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalFormType::hhl_condition` | `hhl_condition() -> HhlCondition \| None` | `CrystalFormType.hhlCondition(x: CrystalFormType): HhlCondition \| undefined` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalSystem` | `class CrystalSystem(enum.Enum)` | `type CrystalSystem = 'Triclinic' \| 'Monoclinic' \| 'Orthorhombic' \| 'Tetragonal' \| 'Trigonal' \| 'Hexagonal' \| 'Cubic'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `crystal_classes::CrystalSystem::ALL` | `list(CrystalSystem)` | `CrystalSystem.ALL: CrystalSystem[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `crystal_classes::CrystalSystem::crystal_family` | `crystal_family() -> CrystalFamily` | `CrystalSystem.crystalFamily(x: CrystalSystem): CrystalFamily` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::CrystalSystem::lattice_systems` | `lattice_systems() -> list[LatticeSystem]` | `CrystalSystem.latticeSystems(x: CrystalSystem): LatticeSystem[]` | TypeScript: a function of the namespace of the union (rule E). |
| `crystal_classes::Eigensymmetry` | `class Eigensymmetry` | `type Eigensymmetry = { kind: … } \| …` | Data enum (rule D). Traits: Display, FromStr, Eq, Hash. |
| `crystal_classes::Eigensymmetry::Class` | `Eigensymmetry.Class(crystal_class: CrystalClass)` | `{ kind: 'Class'; crystalClass: CrystalClass }` | A variant (rule D). |
| `crystal_classes::Eigensymmetry::Cone` | `Eigensymmetry.Cone()` | `{ kind: 'Cone' }` | A variant (rule D). |
| `crystal_classes::Eigensymmetry::Cylinder` | `Eigensymmetry.Cylinder()` | `{ kind: 'Cylinder' }` | A variant (rule D). |
| `crystal_classes::HhlCondition` | `class HhlCondition(enum.Enum)` | `type HhlCondition = 'HSmaller' \| 'HLarger'` | Rule E. Traits: Display, FromStr, Eq, Hash. |
| `crystal_classes::HhlCondition::ALL` | `list(HhlCondition)` | `HhlCondition.ALL: HhlCondition[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |

## Module `magnetic_point_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `magnetic_point_groups` | `module symcrys.magnetic_point_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `magnetic_point_groups::BlackWhitePointGroup` | `class BlackWhitePointGroup(enum.Enum)` | `class BlackWhitePointGroup` | A key (rule K): 58 members named as the variants, made from the symbol; TypeScript `BlackWhitePointGroup.of(symbol: string)`, `toString(): BlackWhitePointGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `magnetic_point_groups::BlackWhitePointGroup::symbol` | `symbol() -> str` | `symbol(): BlackWhitePointGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `magnetic_point_groups::BlackWhitePointGroup::crystal_class` | `crystal_class() -> CrystalClass` | `crystalClass(): CrystalClass` |  |
| `magnetic_point_groups::MagneticPointGroup` | `class MagneticPointGroup(enum.Enum)` | `class MagneticPointGroup` | A key (rule K) whose variants carry data: 122 members named by the rule of the variant names applied to their symbols (`_32`, `_321P`, `_32P`; in Python `Three2`, `Three21P`, `Three2P` by rule K), and the variants as below (decision 5). TypeScript `of(symbol: string)`, `toString(): MagneticPointGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `magnetic_point_groups::MagneticPointGroup::symbol` | `symbol() -> str` | `symbol(): MagneticPointGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `magnetic_point_groups::MagneticPointGroup::schoenflies_symbol` | `schoenflies_symbol() -> str` | `schoenfliesSymbol(): string` |  |
| `magnetic_point_groups::MagneticPointGroup::shubnikov_symbol` | `shubnikov_symbol() -> str` | `shubnikovSymbol(): string` |  |
| `magnetic_point_groups::MagneticPointGroup::allows_property` | `allows_property(property: MagneticTensorProperty) -> bool` | `allowsProperty(property: MagneticTensorProperty): boolean` |  |
| `magnetic_point_groups::MagneticPointGroup::allowed_properties` | `allowed_properties() -> list[MagneticTensorProperty]` | `allowedProperties(): MagneticTensorProperty[]` |  |
| `magnetic_point_groups::MagneticPointGroup::crystal_class` | `crystal_class() -> CrystalClass` | `crystalClass(): CrystalClass` |  |
| `magnetic_point_groups::MagneticPointGroup::black_white_point_group` | `black_white_point_group() -> BlackWhitePointGroup \| None` | `blackWhitePointGroup(): BlackWhitePointGroup \| undefined` | The key of a black-and-white group, `None` (`undefined`) for a white or grey group; the inverse of the constructor `black_white` (`blackWhite`) (decision 5). |
| `magnetic_point_groups::MagneticPointGroup::settings` | `settings() -> list[Setting[MagneticPointGroup]]` | `settings(): Setting<MagneticPointGroup>[]` |  |
| `magnetic_point_groups::MagneticPointGroup::standard_setting` | `standard_setting() -> Setting[MagneticPointGroup]` | `standardSetting(): Setting<MagneticPointGroup>` |  |
| `magnetic_point_groups::MagneticPointGroup::setting` | `setting(number: int) -> Setting[MagneticPointGroup]` | `setting(number: number): Setting<MagneticPointGroup>` |  |
| `magnetic_point_groups::MagneticPointGroup::setting_with` | `setting_with(*, symbol: str \| None = None, axes: AxialSystem \| None = None, unique_axis: UniqueAxis \| None = None) -> Setting[MagneticPointGroup]` | `settingWith(query?: { symbol?: string; axes?: AxialSystem; uniqueAxis?: UniqueAxis }): Setting<MagneticPointGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `magnetic_point_groups::MagneticPointGroup::order` | `order() -> int` | `order(): number` |  |
| `magnetic_point_groups::MagneticPointGroup::crystal_system` | `crystal_system() -> CrystalSystem` | `crystalSystem(): CrystalSystem` |  |
| `magnetic_point_groups::MagneticPointGroup::lattice_systems` | `lattice_systems() -> list[LatticeSystem]` | `latticeSystems(): LatticeSystem[]` |  |
| `magnetic_point_groups::MagneticPointGroup::is_centrosymmetric` | `is_centrosymmetric() -> bool` | `isCentrosymmetric(): boolean` |  |
| `magnetic_point_groups::MagneticPointGroup::is_polar` | `is_polar() -> bool` | `isPolar(): boolean` |  |
| `magnetic_point_groups::MagneticPointGroup::is_enantiomorphic` | `is_enantiomorphic() -> bool` | `isEnantiomorphic(): boolean` |  |
| `magnetic_point_groups::MagneticPointGroup::laue_class` | `laue_class() -> CrystalClass` | `laueClass(): CrystalClass` |  |
| `magnetic_point_groups::MagneticPointGroup::White` | `static white(crystal_class: CrystalClass) -> MagneticPointGroup` | `static white(crystalClass: CrystalClass): MagneticPointGroup` | With `kind == 'White'` (decision 5). |
| `magnetic_point_groups::MagneticPointGroup::Grey` | `static grey(crystal_class: CrystalClass) -> MagneticPointGroup` | `static grey(crystalClass: CrystalClass): MagneticPointGroup` | With `kind == 'Grey'` (decision 5). |
| `magnetic_point_groups::MagneticPointGroup::BlackWhite` | `static black_white(group: BlackWhitePointGroup) -> MagneticPointGroup` | `static blackWhite(group: BlackWhitePointGroup): MagneticPointGroup` | With `kind == 'BlackWhite'`; the constructor, parallel to `white` and `grey` (decision 5). |
| `impl From<crystal_classes::CrystalClass> for magnetic_point_groups::MagneticPointGroup` | `MagneticPointGroup.white(crystal_class)` | `MagneticPointGroup.white(crystalClass)` | The white group: the variant constructor is the only name (rule C). |
| `impl From<magnetic_point_groups::BlackWhitePointGroup> for magnetic_point_groups::MagneticPointGroup` | `MagneticPointGroup.black_white(group)` | `MagneticPointGroup.blackWhite(group)` | The variant constructor is the only name (rule C). |

## Module `plane_point_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `plane_point_groups` | `module symcrys.plane_point_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `plane_point_groups::PlaneCrystalFamily` | `class PlaneCrystalFamily(enum.Enum)` | `type PlaneCrystalFamily = 'Oblique' \| 'Rectangular' \| 'Square' \| 'Hexagonal'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `plane_point_groups::PlaneCrystalFamily::ALL` | `list(PlaneCrystalFamily)` | `PlaneCrystalFamily.ALL: PlaneCrystalFamily[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `plane_point_groups::PlaneCrystalFamily::symbol` | `symbol() -> str` | `PlaneCrystalFamily.symbol(x: PlaneCrystalFamily): string` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlaneCrystalFormType` | `class PlaneCrystalFormType(enum.Enum)` | `type PlaneCrystalFormType = 'SingleEdge' \| 'PairOfParallelEdges' \| 'PairOfEdges' \| …` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `plane_point_groups::PlaneCrystalFormType::ALL` | `list(PlaneCrystalFormType)` | `PlaneCrystalFormType.ALL: PlaneCrystalFormType[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `plane_point_groups::PlaneCrystalFormType::names` | `names() -> list[str]` | `PlaneCrystalFormType.names(x: PlaneCrystalFormType): string[]` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlaneCrystalFormType::edges` | `edges() -> int` | `PlaneCrystalFormType.edges(x: PlaneCrystalFormType): number` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlaneCrystalFormType::eigensymmetry` | `eigensymmetry() -> PlanePointGroup` | `PlaneCrystalFormType.eigensymmetry(x: PlaneCrystalFormType): PlanePointGroup` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlaneCrystalSystem` | `class PlaneCrystalSystem(enum.Enum)` | `type PlaneCrystalSystem = 'Oblique' \| 'Rectangular' \| 'Square' \| 'Hexagonal'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `plane_point_groups::PlaneCrystalSystem::ALL` | `list(PlaneCrystalSystem)` | `PlaneCrystalSystem.ALL: PlaneCrystalSystem[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `plane_point_groups::PlaneCrystalSystem::crystal_family` | `crystal_family() -> PlaneCrystalFamily` | `PlaneCrystalSystem.crystalFamily(x: PlaneCrystalSystem): PlaneCrystalFamily` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlaneCrystalSystem::lattice_systems` | `lattice_systems() -> list[PlaneLatticeSystem]` | `PlaneCrystalSystem.latticeSystems(x: PlaneCrystalSystem): PlaneLatticeSystem[]` | TypeScript: a function of the namespace of the union (rule E). |
| `plane_point_groups::PlanePointGroup` | `class PlanePointGroup(enum.Enum)` | `class PlanePointGroup` | A key (rule K): 10 members named as the variants, made from the symbol; TypeScript `PlanePointGroup.of(symbol: string)`, `toString(): PlanePointGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `plane_point_groups::PlanePointGroup::symbol` | `symbol() -> str` | `symbol(): PlanePointGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `plane_point_groups::PlanePointGroup::settings` | `settings() -> list[Setting[PlanePointGroup]]` | `settings(): Setting<PlanePointGroup>[]` |  |
| `plane_point_groups::PlanePointGroup::standard_setting` | `standard_setting() -> Setting[PlanePointGroup]` | `standardSetting(): Setting<PlanePointGroup>` |  |
| `plane_point_groups::PlanePointGroup::setting` | `setting(number: int) -> Setting[PlanePointGroup]` | `setting(number: number): Setting<PlanePointGroup>` |  |
| `plane_point_groups::PlanePointGroup::setting_with` | `setting_with(*, symbol: str \| None = None) -> Setting[PlanePointGroup]` | `settingWith(query?: { symbol?: string }): Setting<PlanePointGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `plane_point_groups::PlanePointGroup::order` | `order() -> int` | `order(): number` |  |
| `plane_point_groups::PlanePointGroup::crystal_system` | `crystal_system() -> PlaneCrystalSystem` | `crystalSystem(): PlaneCrystalSystem` |  |
| `plane_point_groups::PlanePointGroup::lattice_systems` | `lattice_systems() -> list[PlaneLatticeSystem]` | `latticeSystems(): PlaneLatticeSystem[]` |  |
| `plane_point_groups::PlanePointGroup::is_centrosymmetric` | `is_centrosymmetric() -> bool` | `isCentrosymmetric(): boolean` |  |
| `plane_point_groups::PlanePointGroup::is_polar` | `is_polar() -> bool` | `isPolar(): boolean` |  |
| `plane_point_groups::PlanePointGroup::is_enantiomorphic` | `is_enantiomorphic() -> bool` | `isEnantiomorphic(): boolean` |  |
| `plane_point_groups::PlanePointGroup::laue_class` | `laue_class() -> PlanePointGroup` | `laueClass(): PlanePointGroup` |  |

## Module `plane_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `plane_groups` | `module symcrys.plane_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `plane_groups::PlaneGroup` | `class PlaneGroup(enum.Enum)` | `class PlaneGroup` | A key (rule K): 17 members named as the variants, made from the symbol; TypeScript `PlaneGroup.of(symbol: string)`, `toString(): PlaneGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `plane_groups::PlaneGroup::symbol` | `symbol() -> str` | `symbol(): PlaneGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `plane_groups::PlaneGroup::settings` | `settings() -> list[Setting[PlaneGroup]]` | `settings(): Setting<PlaneGroup>[]` |  |
| `plane_groups::PlaneGroup::standard_setting` | `standard_setting() -> Setting[PlaneGroup]` | `standardSetting(): Setting<PlaneGroup>` |  |
| `plane_groups::PlaneGroup::setting` | `setting(number: int) -> Setting[PlaneGroup]` | `setting(number: number): Setting<PlaneGroup>` |  |
| `plane_groups::PlaneGroup::setting_with` | `setting_with(*, symbol: str \| None = None) -> Setting[PlaneGroup]` | `settingWith(query?: { symbol?: string }): Setting<PlaneGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `plane_groups::PlaneGroup::number` | `number() -> int` | `number(): number` |  |
| `plane_groups::PlaneGroup::crystal_system` | `crystal_system() -> PlaneCrystalSystem` | `crystalSystem(): PlaneCrystalSystem` |  |
| `plane_groups::PlaneGroup::bravais_lattice` | `bravais_lattice() -> PlaneBravaisLattice` | `bravaisLattice(): PlaneBravaisLattice` |  |
| `plane_groups::PlaneGroup::patterson_symmetry` | `patterson_symmetry() -> PlaneGroup` | `pattersonSymmetry(): PlaneGroup` |  |
| `plane_groups::PlaneGroup::centring_translations` | `centring_translations() -> list[FractionArray]` | `centringTranslations(): Rational[][]` |  |

## Module `frieze_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `frieze_groups` | `module symcrys.frieze_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `frieze_groups::FriezeGroup` | `class FriezeGroup(enum.Enum)` | `class FriezeGroup` | A key (rule K): 7 members named as the variants, made from the symbol; TypeScript `FriezeGroup.of(symbol: string)`, `toString(): FriezeGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `frieze_groups::FriezeGroup::symbol` | `symbol() -> str` | `symbol(): FriezeGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `frieze_groups::FriezeGroup::settings` | `settings() -> list[Setting[FriezeGroup]]` | `settings(): Setting<FriezeGroup>[]` |  |
| `frieze_groups::FriezeGroup::standard_setting` | `standard_setting() -> Setting[FriezeGroup]` | `standardSetting(): Setting<FriezeGroup>` |  |
| `frieze_groups::FriezeGroup::setting` | `setting(number: int) -> Setting[FriezeGroup]` | `setting(number: number): Setting<FriezeGroup>` |  |
| `frieze_groups::FriezeGroup::setting_with` | `setting_with(*, symbol: str \| None = None) -> Setting[FriezeGroup]` | `settingWith(query?: { symbol?: string }): Setting<FriezeGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `frieze_groups::FriezeGroup::number` | `number() -> int` | `number(): number` |  |
| `frieze_groups::FriezeGroup::crystal_system` | `crystal_system() -> PlaneCrystalSystem` | `crystalSystem(): PlaneCrystalSystem` |  |
| `frieze_groups::FriezeGroup::patterson_symmetry` | `patterson_symmetry() -> FriezeGroup` | `pattersonSymmetry(): FriezeGroup` |  |

## Module `line_point_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `line_point_groups` | `module symcrys.line_point_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `line_point_groups::LineCrystalFormType` | `class LineCrystalFormType(enum.Enum)` | `type LineCrystalFormType = 'Pedion' \| 'Pinacoid'` | Rule E. Traits: Display, FromStr, Eq, Hash, Ord. |
| `line_point_groups::LineCrystalFormType::ALL` | `list(LineCrystalFormType)` | `LineCrystalFormType.ALL: LineCrystalFormType[]` | **Native:** Python: the iteration of the enum, defined in the order of `ALL`. |
| `line_point_groups::LineCrystalFormType::names` | `names() -> list[str]` | `LineCrystalFormType.names(x: LineCrystalFormType): string[]` | TypeScript: a function of the namespace of the union (rule E). |
| `line_point_groups::LineCrystalFormType::faces` | `faces() -> int` | `LineCrystalFormType.faces(x: LineCrystalFormType): number` | TypeScript: a function of the namespace of the union (rule E). |
| `line_point_groups::LineCrystalFormType::eigensymmetry` | `eigensymmetry() -> LinePointGroup` | `LineCrystalFormType.eigensymmetry(x: LineCrystalFormType): LinePointGroup` | TypeScript: a function of the namespace of the union (rule E). |
| `line_point_groups::LinePointGroup` | `class LinePointGroup(enum.Enum)` | `class LinePointGroup` | A key (rule K): 2 members named as the variants, made from the symbol; TypeScript `LinePointGroup.of(symbol: string)`, `toString(): LinePointGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `line_point_groups::LinePointGroup::symbol` | `symbol() -> str` | `symbol(): LinePointGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `line_point_groups::LinePointGroup::settings` | `settings() -> list[Setting[LinePointGroup]]` | `settings(): Setting<LinePointGroup>[]` |  |
| `line_point_groups::LinePointGroup::standard_setting` | `standard_setting() -> Setting[LinePointGroup]` | `standardSetting(): Setting<LinePointGroup>` |  |
| `line_point_groups::LinePointGroup::setting` | `setting(number: int) -> Setting[LinePointGroup]` | `setting(number: number): Setting<LinePointGroup>` |  |
| `line_point_groups::LinePointGroup::setting_with` | `setting_with(*, symbol: str \| None = None) -> Setting[LinePointGroup]` | `settingWith(query?: { symbol?: string }): Setting<LinePointGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `line_point_groups::LinePointGroup::order` | `order() -> int` | `order(): number` |  |
| `line_point_groups::LinePointGroup::is_centrosymmetric` | `is_centrosymmetric() -> bool` | `isCentrosymmetric(): boolean` |  |
| `line_point_groups::LinePointGroup::is_polar` | `is_polar() -> bool` | `isPolar(): boolean` |  |
| `line_point_groups::LinePointGroup::is_enantiomorphic` | `is_enantiomorphic() -> bool` | `isEnantiomorphic(): boolean` |  |
| `line_point_groups::LinePointGroup::laue_class` | `laue_class() -> LinePointGroup` | `laueClass(): LinePointGroup` |  |

## Module `line_groups`

| Rust | Python | TypeScript | Note |
| --- | --- | --- | --- |
| `line_groups` | `module symcrys.line_groups` | `symcrys` | The family module; TypeScript exports it flat from `symcrys` (decision 1). |
| `line_groups::LineGroup` | `class LineGroup(enum.Enum)` | `class LineGroup` | A key (rule K): 2 members named as the variants, made from the symbol; TypeScript `LineGroup.of(symbol: string)`, `toString(): LineGroupSymbol`. Traits: Display, FromStr, Eq, Hash, Ord. |
| `line_groups::LineGroup::symbol` | `symbol() -> str` | `symbol(): LineGroupSymbol` | The text that `Display` writes, the value of the member in Python. |
| `line_groups::LineGroup::settings` | `settings() -> list[Setting[LineGroup]]` | `settings(): Setting<LineGroup>[]` |  |
| `line_groups::LineGroup::standard_setting` | `standard_setting() -> Setting[LineGroup]` | `standardSetting(): Setting<LineGroup>` |  |
| `line_groups::LineGroup::setting` | `setting(number: int) -> Setting[LineGroup]` | `setting(number: number): Setting<LineGroup>` |  |
| `line_groups::LineGroup::setting_with` | `setting_with(*, symbol: str \| None = None) -> Setting[LineGroup]` | `settingWith(query?: { symbol?: string }): Setting<LineGroup>` | The query as keywords (options), the criteria of the family only (rule K). |
| `line_groups::LineGroup::number` | `number() -> int` | `number(): number` |  |
| `line_groups::LineGroup::patterson_symmetry` | `patterson_symmetry() -> LineGroup` | `pattersonSymmetry(): LineGroup` |  |

## Items of the bindings only

What a binding has that maps no item of the crate. The coverage test of each binding accepts these
exports and members beside the counterparts of the rows, and requires each in its binding. A cell
names the item at its beginning, inside the backticks; the rest (a type) is not read. In Python
`module:name`, an export of the module, or `module:Class.member`, a member of the class
(`symcrys.crystal_classes:CrystalClassSymbol`). In TypeScript `name`, an export of the package,
`type name` a type only; `Class.member`, a static member, and `Class#member`, a member of the
instances; `*.member` and `*#member`, a member that every class but the error class of rule X
may have. `—`: none in that binding.

| Python | TypeScript | Note |
| --- | --- | --- |
| `symcrys:__version__: str` | `version(): string` | The version of the package, which is that of the crate: in Python the module attribute by which a package gives it, in TypeScript a function of the package, as the native module gives it. |
| — | `*#toJSON(): unknown` | Rule R: the JSON form of a class, of plain values or held in the module (decision 16). |
| — | `*.fromJSON(json: unknown)` | Rule R: reads the JSON form of a class back (decision 16). |
| — | `Eigensymmetry.fromJSON(json: unknown): Eigensymmetry` | Rule D: reads back the JSON form of the one union whose variant holds a class (decision 16). |
| `symcrys.magnetic_point_groups:MagneticPointGroup.kind: str` | `MagneticPointGroup#kind: 'White' \| 'Grey' \| 'BlackWhite'` | The variant of a magnetic point group, which a `match` reads (decision 5). |
| `symcrys.crystal_classes:CrystalClassSymbol = Literal[…]` | `type CrystalClassSymbol = …` | Rule K: the union of the symbols of the key. |
| `symcrys.magnetic_point_groups:BlackWhitePointGroupSymbol = Literal[…]` | `type BlackWhitePointGroupSymbol = …` | Rule K. |
| `symcrys.magnetic_point_groups:MagneticPointGroupSymbol = Literal[…]` | `type MagneticPointGroupSymbol = …` | Rule K. |
| `symcrys.plane_point_groups:PlanePointGroupSymbol = Literal[…]` | `type PlanePointGroupSymbol = …` | Rule K. |
| `symcrys.plane_groups:PlaneGroupSymbol = Literal[…]` | `type PlaneGroupSymbol = …` | Rule K. |
| `symcrys.frieze_groups:FriezeGroupSymbol = Literal[…]` | `type FriezeGroupSymbol = …` | Rule K. |
| `symcrys.line_point_groups:LinePointGroupSymbol = Literal[…]` | `type LinePointGroupSymbol = …` | Rule K. |
| `symcrys.line_groups:LineGroupSymbol = Literal[…]` | `type LineGroupSymbol = …` | Rule K. |
| — | `type SymcrysErrorKind = keyof SymcrysErrorData` | Rule X, decisions 15 and 24: the kinds of `SymcrysError`, the names of the variants of `Error`. Python tells the kinds apart by the exception classes of the variants. |
| — | `type SymcrysErrorData` | Rule X, decisions 15 and 24: the data of each kind of `SymcrysError`, the fields of the variant by its name. |
| — | `type SymcrysErrorOf<K extends SymcrysErrorKind>` | Rule X, decisions 15 and 24: the `SymcrysError` of the kind `K`, the member of the union that comparing `kind` narrows to; in Python the exception class of the variant. |
| `symcrys:IntArray = NDArray[int64]` | — | Rule N: the type of a result, exported for the annotations of a caller. |
| `symcrys:FloatArray = NDArray[float64]` | — | Rule N. |
| `symcrys:FractionArray = NDArray[object]` | — | Rule N. |
| `symcrys:IntArrayLike = …` | — | Rule N: the type of an input. |
| `symcrys:FloatArrayLike = …` | — | Rule N. |
| `symcrys:FractionArrayLike = …` | — | Rule N. |

## Decisions

What holds where the rules of `GUIDE.md` §5 leave a choice; the rows above follow them.

1. **Modules.** Python mirrors the public modules of the crate: the generic items at `symcrys`,
   the families at `symcrys.crystal_classes`, …, the lattices at `symcrys.lattices`, and
   `symcrys.tolerances`. TypeScript exports every item flat from `'symcrys'`, the names being unique
   across the modules of the crate; `tolerances` is a namespace.
2. **The dimension `N`.** One class per type of the crate, `N` the length of its data. Where the
   input does not give it (`SymOp.identity`, `CoordinateChange.identity`, the text `(12)` of
   `Hkl`, which is (1, 2) in the plane and h = 12 on the line, the text `x ≤ 1/2` of
   `Inequality`), an explicit argument `dimension`.
   A result whose type depends on `N` is a union in the stubs and declarations, narrowed by
   overloads where the family is known (`Setting[CrystalClass].crystal_forms()` gives
   `list[CrystalForm[CrystalFormType]]`, `CrystalForm` generic over its form type). A wrong
   dimension is an error of decision 17. Values of different dimensions are values of different
   types of the crate: they are never equal (`==`, `equals()` false), and an order or an operation
   between them (`Hkl.compare`, `CoordinateChange.then`) is an error of decision 17. A group of a
   caller (`AffineGroup`, `CartesianGroup`) has the dimension of its operations, all of one: an
   empty list, which the crate makes the group 1, gives none and is refused with a `ValueError`
   (`RangeError`), the identity alone giving the group 1. A `Tensor` has the dimension N whose
   Nⁿ is the number of its components, n its rank; a tensor of rank 0, one component in every
   dimension, takes it as the option `dimension`, which a tensor of another rank may give as well
   and the crate then holds to the number of components; a number of components that is no Nⁿ is
   a `ValueError` (`RangeError`).
3. **Methods of `Setting` that some families lack.** One generic `Setting[K]` whose methods are
   typed on their receiver (`self: Setting[AffineGroupKey]`, `this: Setting<AffineGroupKey>`),
   with one overload per family where the result type depends on it, and then one for a setting
   whose family the type does not tell (a key of a union, as the setting of an `Identified`), of
   the union of the results of the families it holds (`operations(this: Setting<CatalogueKey>)`,
   `wyckoffPositions(this: Setting<CatalogueKey>): WyckoffPosition[] | MagneticWyckoffPosition[]`;
   in TypeScript `Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>`, the keys with settings),
   so that no overload types the result of one family for a receiver that may be of another. Every
   method whose result type depends on the family has it: `operations`, `generators`,
   `describe_operations`, `site_symmetry`, `wyckoff_position(s)`, `crystal_form(s)`,
   `cartesian_operations`, `cartesian_generators`, `cartesian_group` and `point_group`;
   `tensor_form`, whose result is one type and whose argument depends on the family, has none, as
   an argument of either kind would take the wrong one of a known family too. A call for another
   family raises `TypeError`. The methods of `CartesianGroup` that the crate gives by the time
   reversal of its operations follow the same scheme by the kind of the group: `point_group` and
   `allowed_properties`, whose result type depends on it, have one overload for a group whose kind
   the type does not tell (`CartesianGroup.fromJSON`); `tensor_form` and `allows_property`, whose
   argument depends on it, have none.
4. **Time reversal and translation parts.** `time_reversal` is `None` (`undefined`) for an
   operation without a time-reversal part and a `bool` for a magnetic one; the translation part
   is `None` or an array. The kind of an operation follows `GUIDE.md` §5, "Kinds of a generic
   type". Where a caller gives the parts, their values are the arguments whose types the crate
   reads, and state the kind: `SymOp(linear, translation=None, *, time_reversal=None)`,
   `SymOp.read(linear, translation, *, time_reversal=None)`, always affine, and
   `CartesianOp(matrix, *, time_reversal=None)` make an affine operation of a translation part
   given and an operation of a magnetic group of a time reversal given, `False` included; a group
   of a caller (`AffineGroup`, `CartesianGroup`) has the kind of the operations given, and a list
   that mixes two kinds is a `TypeError`; a `CartesianGroup` of operations with a time-reversal
   part is magnetic. Every `fromJSON` that reads an operation (`SymOp.fromJSON`,
   `CartesianOp.fromJSON`, and those of the results that hold operations) reads the package's
   own form back, whose fields are the parts and so name the kind: it reads the values of the
   parts, as the constructor does, and infers no kind from a caller's input. Where a caller of
   the crate states the type of the result, the options `affine` and `magnetic` state it,
   absent (`False`) the plain kind, without a translation and without time reversal:
   `SymOp.identity(dimension, *, affine=False, magnetic=False)` and
   `SymOp.parse(text, *, affine=False, magnetic=False)`, typed by overloads per combination,
   with a union where an option is a boolean known at run time only. An option of a kind is named
   for the kind and a value for the value: `affine` and `magnetic` state the kind, an affine
   operation or one of a magnetic group, while `translation` and `time_reversal`
   (`timeReversal`) are the values of the parts of one, and the identity of a magnetic group,
   which `magnetic` makes, does not reverse time. `SymOp.parse` reads the text as the type
   the options state, in the first of the dimensions 1, 2 and 3 in which the crate reads it (no
   text is read in two); the kind is never read from the text, and a text of another kind (a
   moment or a last entry ±1 without `magnetic`, neither with it, a constant term without
   `affine`) is refused with the crate's error, followed by the options under which the
   crate reads it (rule X). A text read in no dimension is refused with the crate's error of
   reading it as that type in the dimension of its coordinates: the number of the entries
   separated by commas before a `[`, less a last entry ±1 that follows at least one coordinate
   where there is no `[`, which the crate reads as a time reversal in either kind (and refuses in
   an operation without time reversal), 1 to 3; any other number, three dimensions. The count
   decides the dimension of the refusal only. `Coordinates.parse`, which takes no dimension
   either, reads its text in the first of the dimensions 1, 2 and 3 in which the crate reads it
   and refuses a text read in none, for the same reason, with the crate's error of reading it in
   the dimension of the number of its entries separated by commas, 1 to 3; any other number, three
   dimensions. `CoordinateChange.parse` reads its text in the same way, and refuses a text read in
   none with the crate's error of reading it in the dimension of the number of its basis vectors,
   the entries separated by commas before a `;`, 1 to 3; any other number, three dimensions. Two
   operations of different dimensions or kinds are never equal; their product is a
   `TypeError` for different kinds and a `RangeError` for different dimensions.
5. **`MagneticPointGroup`.** 122 members named by the rule of `GUIDE.md` §5 applied to the short
   symbol of each group (`_32` for `32`, `_321P` for the grey `321'`, `_32P` for `32'`, as the
   variant of `BlackWhitePointGroup`; in Python `Three2`, `Three21P` and `Three2P` by rule K),
   defined in the order of `ALL`. The variants are the
   class-level constructors `white`, `grey` and `black_white` (TypeScript `blackWhite`), which are
   also the counterparts of the two `From` impls; what a `match` reads is the attribute `kind`
   (`'White'`, `'Grey'`, `'BlackWhite'`), the crate's `crystal_class()` and the accessor
   `black_white_point_group()` (TypeScript `blackWhitePointGroup()`), the `BlackWhitePointGroup`
   of a black-and-white group and `None` (`undefined`) otherwise, the counterpart of the crate's
   `MagneticPointGroup::black_white_point_group`.
6. **The text form of `Setting`.** Python `Setting(CrystalClass, "-3 2/m")`, TypeScript
   `Setting.parse(CrystalClass, '-3 2/m')`; `str(s)` and `toString()` write it.
7. **`Rational` in TypeScript.** An immutable class with numerator and denominator and the text
   `1/2`, without the arithmetic of the crate. `Rational.fromNumber` (`Rational::from_f64`) is
   exact, so that a result with a denominator beyond 2⁵³ (0.1 is 3602879701896397/2⁵⁵) is
   refused as `Overflow` (rule N). `ZERO` and `ONE` are static getters that give the crate's
   constant at each read, no instance the package holds (decision 11); `fromJSON` reads
   `{ numerator, denominator }` through the constructor of the crate, which reduces.
8. **Exact and floating-point input.** Python: an entry `int` or `Fraction` (`bool` refused) is
   exact, `float` is floating point; an array of `int64` is exact, of `float64` floating point, of
   `object` by its entries; `int` and `float` in one input are floating point, `Fraction` and
   `float` a `TypeError`. TypeScript: exact where every entry is a `Rational`, floating point
   where every entry is a `number`, a mix a `TypeError`. `[0, 0, 0]` is exact in Python and
   floating point in TypeScript, exact there only as `Rational`s.
9. **`Voigt`.** An array of shape (6,), (3, 6), (6, 3) or (6, 6); the shape is the variant, the
   one exception to rule D.
10. **Enums with data** (rule D). In Python a class with nested immutable subclasses per variant,
    matched with `match`; in TypeScript a union told apart by `kind`; the fields of a tuple
    variant are named after their type in both.
11. **Equality and order.** The keys of TypeScript are module-level singletons made from static
    data, so that `===` holds for equal keys and they serve as keys of a `Map`. Settings and the
    other classes are compared with `equals(other)`; no setting is held as one instance, which
    would be a cache of results of the crate. `X.compare(a, b)` is the counterpart of `Ord`;
    `Hash` has none in TypeScript. `CartesianGroup` has no equality, as in the crate.
12. **Enumerations** (rule E). In TypeScript unions of string literals, their methods and text
    form functions of a namespace of the same name. The namespace of an enumeration, with data or
    without, and of a struct of fields only with a `Default` (`MonoclinicCell`), is a frozen
    constant object of its functions and constants, typed by an object type written out in its
    declaration (decision 24) that documents each, so that `default`, a reserved word, is one of
    them (`CellChoice.default()`), which a `namespace` of TypeScript cannot declare. A name that
    is no member of the union, where a member is asked, is a `TypeError`. In Python no method of
    the crate shadows the enum's own `name` and `value`: the text of a `RhombohedralSetting` is
    its `Display`, the number of a `TensorRank` is `number`, and that of a `VoigtFactor` is
    `factor`.
13. **The bounds of the kinds of tolerance** (`ToleranceKind::BOUND`) are constants
    `<KIND>_TOLERANCE_BOUND`: module-level constants of `symcrys.tolerances` in Python, constants
    of the namespace `tolerances` in TypeScript. In TypeScript the entry of the package reads the
    constants from the crate once it has initialised the native module, before its import
    resolves: `tolerances` is a frozen object of them, and `EPSILON` a binding of the module that
    is set then (`let` in the declarations), as no module of the package calls the native module
    while it is evaluated.
14. **`SymmetryElementsExceeded.count`** is `int` and `number`: the crate saturates it at
    `LARGEST_EXACT_COUNT`, 2⁵³ − 1, an integer that a `number` holds exactly; where the count
    equals it, the box meets at least that many elements.
15. **The data of an error** holds the fields of the variant only; TypeScript narrows it by the
    error's own `kind` (`SymcrysError` typed as a union of `{ kind: 'InvalidTolerance'; data: {
    value; kind; bound } }` and the others), so that no field of the crate is renamed; the `kind`
    of `InvalidTolerance` is a union of the crate's texts of the kinds. The declarations give the
    name `SymcrysError` a type and a value: the type is the union of one interface per kind, each
    a `RangeError` with its readonly `kind` and `data` (`SymcrysErrorOf<K>`, of the kinds
    `SymcrysErrorKind` and the data `SymcrysErrorData`, exported by decision 24); the value is the
    class of the errors, declared as an abstract constructor, so that `instanceof SymcrysError`
    narrows a caught value to the union and a caller makes no error of its own. The coverage test
    reads the pair as a class. `data` is frozen; a field that holds a class of the package holds
    its instance (the `Rational` of `NotInteger`).
16. **Results and handles.** A result with methods or a text form is an immutable class; a result
    with fields only is a readonly plain object, unless a field holds a class. In TypeScript a
    class holds plain values and has `toJSON()` and `fromJSON()`, except the values the crate
    prepares or checks when they are made (`AffineGroup`, `CartesianGroup`, `PointGroupMap`,
    `Tensor`, `OrthogonalMatrix`), which hold the crate's value in the module, released by the
    garbage collector, and write the data they were made from: an `AffineGroup` the operations of
    the caller, `{ operations }`; a `Tensor` its specification, its components, its dimension and
    the tolerance where the caller gave one, `{ spec, components, dimension, tolerance? }` (a
    tensor read from Voigt's notation its components and the tolerance it was read with, a rotated
    tensor the tolerance of the tensor it was rotated from); an `OrthogonalMatrix` its matrix and
    the tolerance likewise, `{ matrix, tolerance? }`; a `CartesianGroup` the operations of the
    caller and the tolerance it was made within, `{ operations, tolerance }`, which the crate
    holds and gives (`CartesianGroup::tolerance`), where it gives none of a tensor or a matrix;
    a `PointGroupMap`, which the crate makes of a group only, the elements of that group,
    `{ group }`, of whose `AffineGroup` `fromJSON` asks the map. `fromJSON` reads a missing
    tolerance as the default, as the constructor does. The Cartesian group of a setting, a handle
    to static data of the crate, writes the Cartesian operations of the setting and the tolerance
    the crate holds for it; the map of a setting writes the operations of the setting. Both read
    back as the groups of a caller made of them.
17. **Errors** (rule X). A wrong type is a `TypeError`; a wrong shape, length or dimension a
    `ValueError` (Python) or `RangeError` (TypeScript) with the binding's text; a value refused by
    the crate or as an overflow at the boundary is `SymcrysError` of the crate's variant (Python:
    a subclass of `ValueError`; TypeScript: a subclass of `RangeError`). The texts of the crate are
    language-neutral (`GUIDE.md` §5, "Errors"); the binding names the operation as its caller
    called it, in the case of its language, and writes the texts of its own refusals at the
    boundary in the voice of its language.
18. **Loading** (the npm package). The entry for browsers, bundlers and CDNs initialises the module
    by a top-level `await`, so that every function is synchronous once the import has resolved. The
    package keeps it, though it holds the first render of an application that imports the package
    statically until the module is loaded: an entry without it would make every function
    asynchronous, or a call before the initialisation an error, where an application that renders
    first imports the package dynamically. The entry for Node, chosen by the condition `node` of
    `exports`, reads the `.wasm` file and initialises it synchronously, without a top-level `await`,
    so that `require` loads the package as well as `import`. The conditions hold for an import by
    name only; imported by its path, from a copy of `dist/` and `pkg/` that an application serves
    without a bundler, the entry for browsers loads in Node as well: it reads the file where its
    address is a `file:` URL, by `process.getBuiltinModule`, which no bundler has to resolve. The
    glue alone names the file in a `new URL`, by which a bundler finds it. `engines` names Node
    22.12, from which `require` loads an ES module; the package sets no `sideEffects`, which would
    let a bundler drop the initialisation. How an application loads the package (in Vite, in a
    progressive web app, after its first render) is a section of [the chapter "Getting started" of
    the guide](../docs/getting-started.md#the-npm-package-in-a-web-application); the limit of the
    precache it sets for a progressive web app is the budget of the module below, so that it holds
    for every version of the package.
    The module is built in the profile `wasm` of the workspace (`opt-level = "s"`, LTO, one codegen
    unit, `panic = "abort"`, the names of the functions stripped), so that the profiles of the crate
    stay as they are. A module that reached the calls the benchmarks time measured 1.70 MB, 0.52 MB
    gzipped, of which the core 1.55 MB, 0.48 MB gzipped; the core at level 3 with LTO measured 2.61
    MB, 0.75 MB gzipped, so that `wasm` takes 41 % off its bytes and 36 % off it gzipped, and its
    slowest calls (groups of a caller in floating point) take two thirds of their time in `wasm`.
    `wasm-opt` would take another 28 % off the bytes and 7 % off the gzipped module, and is not
    used. The binding reaches the analyses of the crate in each dimension and family it serves,
    beyond those calls: with the point groups of every family bound it measured 2.50 MB with the
    section of the names of the functions, which is no part of the code, and 1.98 MB without; the
    unions told apart by `kind` read by one reader of objects, without the tagged enums of `serde`,
    and the members of the enumerations found by one function for all, it measures 1.81 MB, 0.62 MB
    gzipped; with the groups with translations bound as well (their Wyckoff positions, site
    symmetries and orbits of points, distances, symmetry elements and asymmetric units, of which the
    binding's own functions are about 0.12 MB) 2.55 MB, 0.85 MB gzipped; with the groups of a caller
    bound as well (the values held in the module, their identification and the Cartesian analyses)
    2.97 MB, 1.00 MB gzipped, and at level 3 with LTO 5.33 MB, 1.60 MB gzipped; with the results as
    flat data (decision 20) 2.95 MB, 1.00 MB gzipped; with the tensors and the magnetic point groups
    bound as well, the whole API, 3.24 MB, 1.08 MB gzipped; with the input as flat data as well
    (decision 20) 3.22 MB, 1.08 MB gzipped. Its budget is 4 MiB of the raw module while the bindings
    are built, held by the tests of the package; it is measured again and fixed once the npm package
    binds the whole API, and changes with this decision only.
19. **Examples.** Every doc comment has an example that runs and states its results: in Python a
    doctest, in TypeScript a block after `@example` in which a line `expression; // => value`
    states the value of the expression. A test of each binding runs the examples of everything the
    package exports and of every public member of its exported classes (in Python the methods,
    properties and the getters of native classes, which `doctest` does not find; in TypeScript the
    members of classes, namespaces and the constant objects of decisions 12 and 13), checks the
    results, and requires an example on each. In Python the docstring of a native class describes
    its constructor, the arguments and what it raises included, as Python shows no docstring of a
    native constructor.
    The README of each package, as the package holds it, is checked by the tests of the package, by
    the info strings of its fenced blocks: a block `pycon` (Python) or `ts` (TypeScript) is an
    example, run as those of the docstrings or of the declarations; a block `sh` is a command; any
    other info string is refused. The README of the repository shows an example in the three
    languages, a block `rust` (a doctest of the crate), `pycon` and `ts`, each run by the tests of
    its language. The chapter "Getting started" of the guide shows, beside its example in three
    languages, how a web application loads the npm package, and the test of that package checks its
    blocks in TypeScript: a block `ts` is an example, run likewise; a block `{code-block} ts` or
    `{code-block} tsx` with the path of a file as its caption is a file of an application, which
    needs the application's dependencies (Vite, its plugins, React) and is not run: the files are
    compiled together under `strict` against the declarations of the package and declarations of the
    types they use of those dependencies, which the test declares. A block in TypeScript or
    JavaScript fenced otherwise is refused.
20. **The boundary of the npm package.** Data cross the boundary as flat data, in both
    directions in one encoding: their numbers in one `Float64Array`, a number as it is, an integer
    as its `number`, a boolean as 0 or 1, a text as its UTF-16 code units, a list after its
    length, an option after a tag 0 or 1, a value of one of several shapes after the index of its
    shape (the array of Voigt's notation), a rational as its numerator and denominator, a struct as
    its fields in order, a key as its ordinal (decision 23). A `Float64Array` holds every `number`
    exactly and crosses as one copy, where an array or an object read or written entry by entry
    costs a call of the boundary per entry or field, which outweighs what the crate computes for
    a small array (the rotation of a tensor).
    - **Results.** A structured result (a value of the package, a list, an option) is written from
      the values of the crate by one encoder of the native module, in the order in which one reader
      of the layer reads it back into the values of the package; reading reshapes, derives nothing,
      and checks that it reads every number written. An integer beyond ±(2⁵³ − 1) makes the result
      an `Overflow` of the operation (rule N). A plain number, boolean or string, an optional
      string and a list of strings cross as the values wasm-bindgen makes of them.
    - **Input.** An array of numbers that a caller passes, or that a value of the package passes
      back with a question (a vector, a matrix, the components of a tensor, a point, the indices
      of a direction or a face, an operation, a change of coordinates, coordinates, a description
      or a symmetry element whose answer the crate computes from its fields, a site symmetry, a
      list of them), is written by one writer of the layer (`Input` of `ts/flat.ts`) into one
      `Float64Array` per argument, and read by one reader of the native module in the same order,
      which refuses an input not read as written with an `Error` that no caller causes. A value
      of the package passes its data as one argument (an operation its parts, a change P and p).
    - **Where the checks are.** The layer checks, as it writes an array, what the conversion
      needs, and the native module does not check it again: an array where a list or a row is
      asked, a number for each entry, an integer within ±(2⁵³ − 1) where an integer is asked, a
      `Rational` where a caller passes exact numbers (in a JSON form a `Rational` or an object of a
      numerator and a denominator, which the crate reduces), a boolean or a text where a field is
      one; it names the entry as the caller passed it (`entry 1 of row 0 of the linear part of the
      operation`). It reads every list of a caller by index, so that a hole, an index at which the
      caller wrote no entry, is refused as `undefined` is (the iterating methods of arrays skip
      holes), and an optional field is absent where it is `undefined` only: `null` is refused as a
      value of the wrong type, in a JSON form as in the arguments of a constructor. An integer that
      is none it passes to the native module's check of a caller's integer (`checked_integer`),
      which refuses it with a `TypeError` or as an `Overflow`, so that every integer of a caller
      is refused by one function in one text, and also checks the integers of the JSON forms that
      the layer reads. The native module checks the single numbers
      and texts a caller passes (a dimension, an index, a tolerance, a symbol, the parameters of a
      cell), what the types of the crate decide of an array (its length against the dimension, the
      rows of a square matrix, n of a description from 0 to 255, a member by its name), and
      converts the results; the crate checks the values. The layer also checks that an argument
      that is to be an object of the package is one (`instanceof`), and throws each refusal of the
      native module as the error of the language. Each function of the native module serves one
      function of the layer and names it in its errors, but for `checked_integer`, which serves
      every function of the layer that reads an integer of a caller in an array or a JSON form,
      and `checked_byte`, which serves every reader of a JSON form of a field that the crate holds
      as an unsigned integer of 8 bits (the n of a symmetry element, the orders of the rotations
      of `DirectionElements`), from 0 to 255 in the one text of the native module for such a
      field: their errors name them `Input.integer`, which the function of the layer that calls
      them replaces by its own name. An integer in the data of an error beyond
      ±(2⁵³ − 1) makes the error an `Overflow` of the operation (rule N), and a count or index
      that is negative, or beyond the counts of the crate, is a `RangeError`.
    - **Plain data.** The refusals, the results that are irregular objects told apart by `kind`
      (the cells of the Bravais lattices, an `Eigensymmetry`), the constants of the tolerances,
      read once, and the objects a caller passes that hold no array of numbers (the options, the
      objects told apart by `kind`: a cell, an eigensymmetry, a defect) are plain data of types of
      the binding, converted by `serde-wasm-bindgen`.

    Where a method takes exact or floating-point input, or a lattice direction or face beside them
    (rule S), the layer tells the kinds apart by the `Rational`s, `Uvw` or `Hkl` it is given, a mix
    of `Rational`s and numbers a `TypeError`, writes the value as its kind asks and passes the kind
    with it. A value of the package holds the data the crate gave it and passes them back with each
    question, which the crate reads again (`LatticeBasis`, `CoordinateChange`); a value the crate
    makes only from a text holds that text (`SymbolicIndices`, `SymbolicDirection`). A value held in the module (rule Q)
    is an object of a class of the native module, which the class of the layer holds in a private
    field: its `free()` and `[Symbol.dispose]` are no members of the layer, and the finalization
    registry that wasm-bindgen generates for the class releases the crate's value once the garbage
    collector has taken the object; the map of an `AffineGroup` shares its group in the module.
21. **Values of fields and values of text** (TypeScript). A struct of the crate whose fields are
    public (`CellParameters`, `PlaneCellParameters`, `CellAngles`, `Coordinates`, `Inequality`) is
    made by its constructor from the object of its fields, named as in the crate in `camelCase`, the
    same object as its JSON form: `new CellParameters({ a, b, c, alpha, beta, gamma })`. A value has a
    JSON form that reads back as the value (decision 16), so that a field that JSON cannot hold, a
    number that is not finite, is refused where the value is made, a `RangeError` with the
    binding's text. A value that the crate makes from its text only, without a constructor of its
    parts (`SymbolicIndices`, `SymbolicDirection`), has no public constructor; its JSON form is the text that the crate
    writes and what reading it needs besides (`{ text, dimension }`), read back by the crate.
22. **Results the crate makes only itself** (TypeScript). A result of the crate without a
    constructor of its parts (`SymbolPosition`, `DirectionElements`, `SiteSymmetry`, `OrbitEntry`,
    `Identified`, `AffineIdentified`, `CartesianIdentified`, `CrystalForm`, `WyckoffPosition`,
    `MagneticWyckoffPosition`, `WyckoffDistance`, `AsymmetricUnit`, `AsymmetricUnitCondition`, `FamilyGroupMap`, `TensorForm`,
    `ComponentClass`), and a struct of public fields of which the package makes no value of a caller
    (`AffineOperationDescription`, `SymmetryElement`), holds the data the crate gave it. Its
    `equals` compares them field by field, each as its own type compares (a number, a string, a
    boolean or a key by `===`, a value of the package by its `equals`, which asks the crate): the
    crate's equality of the fields, derived in the crate; a value of another class or dimension is
    never equal. Its `fromJSON` checks the shape and the types of the fields (an n or an order of a
    rotation an integer from 0 to 255, the crate's `u8`), never values of the domain such as the
    orders of rotations, which would be a table of the domain in the binding, and refuses with a
    `RangeError` what the crate never gives (a zero direction, indices that the crate gives
    ascending, each once, in another order (the operations of a site symmetry, of an entry of an
    orbit and of a Wyckoff position, the vertices of a facet), parts of different dimensions or
    counts, a setting of another group than the key, a correspondence that does not name the
    operations of a whole group), and makes the value of them, a field that is a value of the
    package read by its own `fromJSON`, whose errors name the outer reader (GUIDE.md §5, "Errors")
    and say after their text, which stays as it is, in which part of the form the value stands
    (`AffineGroup.fromJSON: linear must be an array, not undefined; in entry 1 of operations`, `…;
    in direction of entry 1 of directions`), and a field that is a member of an enumeration of the
    crate (a kind of element, of operation, of crystal form) read by its name in the native module,
    as every member is (decision 20); a field whose class the JSON form cannot tell is written with
    the name of its class beside it (`siteType` of a `SiteSymmetry`, `imageType` of an `OrbitEntry`:
    `'Uvw'` or `'Hkl'`; a point needs none, its coordinates, numbers or the JSON forms of
    `Rational`s, telling exact from floating point), and a value of a key of a family (`Identified`)
    is read in the family its caller names, as a `Setting` is (`Identified.fromJSON(K, json)`).
    Parts that the crate never gives together are, besides those named, an operation of the
    site-symmetry group of a point under a point group with a translation part or a lattice
    translation that is not zero, affine operations in that of a direction, a field of a description
    or an element that its kind does not have (a glide vector of a rotation, an inversion point of a
    mirror, a location of a translation) and the absence of one that it has (the intrinsic
    translation of a glide, the axis of a mirror), an index of a facet or an edge of no inequality
    or vertex, conditions of an asymmetric unit of other inequalities than its own, edges of one not
    of the plane, an orientation of a
    `CartesianIdentified` that is no square matrix of finite numbers of the dimension of the family,
    and Cartesian operations in the site-symmetry group of a site that is no Cartesian direction, a
    point in floating point; another number of moments of a magnetic Wyckoff position than of its
    coordinates, or a moment that is no square matrix of their dimension; a linear part of an affine
    description with time reversal (one of another kind than its operation is taken, as the crate
    has no question that tells them apart); a correspondence onto a family group that does not map
    onto each of its operations, one of an `Identified` or an `AffineIdentified` that does not name
    each operation of the group once, and one of a `CartesianIdentified`, of whose group a caller
    gives any operations that generate it, that names operations of which the crate makes another
    group; rows of a tensor form of another length than the 3ⁿ components of its rank, a parameter
    that is no list of n indices from 0 to 2, another number of parameters than rows of the basis or
    of relations than of the components that are no parameter. The operations of a site-symmetry
    group are `SymOp`s or, of a Cartesian direction under a `CartesianGroup`, `CartesianOp`s, which
    their JSON forms tell apart (a `CartesianOp` writes a `matrix`), all of one kind:
    `SiteSymmetry.fromJSON` gives the union of the two, whose `pointGroup` has a signature of its
    own. An integer of a JSON form is read as an integer of a caller (rule N): beyond ±(2⁵³ − 1) an
    overflow, a negative index or a count below 1 a `RangeError`. A method of the crate on such a
    value whose answer the crate computes from its fields
    (`AffineOperationDescription.lineDirection` and `symbol`, `SymmetryElement.dimension`) passes
    the fields back, which the native module reads as the crate's struct; the edges of an asymmetric
    unit of the plane, which the crate computes of a unit it makes only itself, are data the crate gave with
    the unit, part of its JSON form. The JSON form of an `OperationDescription` holds the fields and
    the dimension, which the identity and the inversion do not show; the crate makes a description
    of a caller from its text only, so that `fromJSON` takes the fields that the crate reads back
    from the Seitz symbol it writes of them, and refuses all others with a `RangeError`: those of no
    point operation of the dimension (a reflection without its normal, an identity with an axis, the
    zero direction, an n that is not that of the kind), and an axis that is not written as the crate
    writes it, with coprime indices and one of them positive. A refusal of a JSON form names a field
    as the form writes it (`linear`, not `the linear part`), an entry of a list `entry 1 of
    operations` and a row of a matrix `row 0 of basis`, in every reader, those of the values with a
    constructor included. A method of space only (`DirectionElements.rotation`) is refused for
    another dimension by the layer, which knows the dimension of the data it holds (decision 17).
23. **Keys and settings at the boundary.** In both bindings a key crosses the boundary as its
    ordinal, its 0-based position in `ALL` (`CatalogueKey::ordinal`): the members of a key are
    made from `crates/members.txt` in the order of `ALL` (rule K), which the test of the mapping
    holds equal to the crate; the key of a caller crosses as its position, which the native module
    takes as the key at that position of `ALL`, and a key in a result as the ordinal the crate
    gives, which the layer reads as the member at that position, so that no key is found by
    writing the others. Reading a text is the crate's `FromStr`, writing it its `Display`, the
    order its `Ord`. In Python the member of the `enum.Enum` is the key, its position that of the
    member in its class (`_position`, and `_at` for a position the native module gives), read
    from a text by the constructor (`CrystalClass("4/mmm")`, through `_missing_`), written by
    `str()`, ordered by `<`, `<=`, `>` and `>=`. In TypeScript a key holds its symbol as the crate
    writes it and its ordinal, its singleton made from `crates/members.txt`; `of(symbol)` and
    `fromJSON(json)` are the crate's `FromStr`, `toString()` its `Display`, `compare` its `Ord`.
    In both bindings the families are listed once in the native module, `every_family!`, with
    the dimension, the kind and the criteria of the query of each, the kinds `point`, `magnetic`
    and `affine`; the key of the black-and-white point groups, a subset of the magnetic point
    groups with a key of its own and no settings (`GUIDE.md` §4, "No duplicates"), is listed with
    them as the kind `subset of` the family whose keys it names, so that its key is read, written,
    compared and ordered as every key is, and `CatalogueKey`, of which it is an implementor in the
    crate, holds it. Every other list of them and every dispatch over them in the native module
    (of a key by the name of its class, of a setting by its family, the families a refusal names,
    the traits of a key type that its kind decides) is made of it; the native function of a
    method of one family alone takes the position of the key without the name of its class and
    is named after its family (`plane_group_bravais_lattice`). The list of the npm package is in
    `src/settings.rs`, with the key type of each family, and the unit test of that module, which
    reads the sources of the native module, holds that no other item names several families; the
    list of the Python package is in `src/families.rs`, with the module of the crate that has the
    key type of each family, which is the module of the package that exports its class
    (decision 1), and `tests/test_families.py`, which reads the Rust sources of the native module,
    holds that no other item names several families. No code of the layer in Python lists them:
    the class of each family is in the module of its family, its kind the base of its class
    (`_PlainPointGroupKey`, `_PointGroupKey`, `_AffineGroupKey`, and `_Key` for the subset), and
    the unions of the key types of `symcrys._types`, type aliases, are held equal to those bases;
    the same test holds this, and the kind, the query and the family of a subset of each entry of
    `every_family!` against the classes.
    The rest of this decision is of TypeScript. The crystal class of an `Eigensymmetry` that a caller passes (to
    `Eigensymmetry.format`, or in the JSON form that `Eigensymmetry.fromJSON` reads) crosses as its
    symbol, which the native module reads back as the key whose `Display` it is, exactly, refusing
    any other text with a `TypeError`. A setting holds its key and its number, which it
    passes with each question; the native module asks the key for `setting(number)`, and `equals`
    compares the key by `===` and the number, the crate's equality of a setting. The family of a key
    is told by its class, so that a method that some families lack is refused with a `TypeError`
    before the native module is called (decision 3). The query of `settingWith` is the options
    object of the call, read as every options object (rule O), its options the criteria of the
    family, each optional and `undefined` as none; an option the family does not take is a
    `TypeError`, as the types of the declarations forbid it. The unions `CatalogueKey`,
    `PointGroupKey`, `AffineGroupKey` and `MagneticGroupKey` hold the key types the package binds,
    and grow with them. The families are listed once in the layer as well (`FAMILIES` of
    `ts/keys.ts`, with the class, the dimension and the kind of each, in the order of
    `every_family!`); every other list of them and every dispatch over them in the layer is made
    of it, which `tests/families.test.js` holds; the unions, which the declarations write out
    (decision 24), are checked against `FAMILIES` when the layer is compiled.
24. **Names in the declarations** (TypeScript). Every name that a published declaration of the
    package uses is exported by the package or is a type of TypeScript or of its standard library,
    so that a caller can write every type the declarations give; a test of the declarations holds
    it. A type has a name of the package where it is an item: the counterpart of a row, or an item
    of the bindings only that a caller names in its code to tell values apart or to hold them,
    which the declarations could not write out without repeating a declaration: the unions of the
    symbols of the keys (rule K) and the kinds, the data and the error of each kind of
    `SymcrysError` (decision 15). Every other type is written out where it is used, and a name the
    layer gives it for its own code appears in no published declaration:
    - the options of a call and the query of `settingWith`, `{ readonly tolerance?: number |
      undefined }`, as the options types of the crate are folded into them (rule O);
    - the type of a constant object of functions and constants (decisions 12 and 13), which a
      caller names `typeof CellChoice`;
    - a generic type of the package over the forms of one value: an operation of any kind
      `SymOp<boolean | undefined, readonly Rational[] | undefined>`, the operations of a site
      symmetry `PointOp<boolean | undefined> | AffineOp<boolean | undefined>`, the crystal forms
      of any dimension `CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>`;
    - a union of string literals (`'Uvw' | 'Hkl'`). The unions of rules E and K, which are items,
      are declared as such a union of their members, which `scripts/members.mjs` writes from
      `members.txt` where the modules of the layer declare them and the build checks (rule K;
      `export type CellAngle = 'Alpha' | 'Beta' | 'Gamma';`).
