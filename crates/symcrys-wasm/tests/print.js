// The printed tables of the groups with translations that the tests of the package hold, as the
// transcriptions of `references/` give them, each line a group, transcribed into this file as
// they are (the tests also run from the packed package, without `references/`):
//
// - ITA 2016 Chapter 2.2, the 17 plane groups, pp. 176–192 (`references/itc/vol-a-2016-plane-groups.md`);
// - ITC Vol. E, 2nd ed. (2010), Part 2, the 7 frieze groups, pp. 32–38
//   (`references/itc/vol-e-2010-frieze-groups.md`);
// - ITA 2016 Table 3.2.3.1, the Wyckoff positions of the 10 plane point groups, pp. 742–744
//   (`references/itc/vol-a-table-3.2.3.1.md`), and of Table 3.2.3.2 those of the crystal classes
//   4mm, -42m and m-3m, pp. 750, 751 and 769, with the face forms of 4mm and m-3m
//   (`references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md`);
// - D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D, the line groups `p1` (1.1.1) and `pm`
//   (2.1.4) (`references/litvin/magnetic-space-groups-2007-line-groups.md`);
// - ITA 2016 Table 3.2.2.1, the tensor properties of the 21 noncentrosymmetric crystal classes,
//   p. 738 (`references/itc/vol-a-table-3.2.2.1.md`), and ITC Vol. D (2013) § 1.1.4.10.6, the
//   numbers of independent components of the fourth-rank tensors, pp. 27–29
//   (`references/itc/vol-d-table-1.1.4.10.6-rank-4-counts.md`).
//
// A line is `number|symbol|point group|system|Patterson symmetry|symmetry operations|generators
// selected|asymmetric unit|positions`, the positions `multiplicity letter site-symmetry
// coordinates;…` separated by ` / `, the coordinates of a centred group those of the (0,0)+ set;
// the asymmetric unit of `p1` of the line, which Litvin prints with z, is written with x.

/** The plane groups (ITA 2016 Chapter 2.2). */
export const PLANE_GROUPS = `
1|p1|1|Oblique|p2|(1) 1|none|0 <= x <= 1; 0 <= y <= 1|1 a 1 x,y
2|p2|2|Oblique|p2|(1) 1; (2) 2 0,0|(2)|0 <= x <= 1/2; 0 <= y <= 1|2 e 1 x,y;-x,-y / 1 d 2 1/2,1/2 / 1 c 2 1/2,0 / 1 b 2 0,1/2 / 1 a 2 0,0
3|pm|m|Rectangular|p2mm|(1) 1; (2) m 0,y|(2)|0 <= x <= 1/2; 0 <= y <= 1|2 c 1 x,y;-x,y / 1 b .m. 1/2,y / 1 a .m. 0,y
4|pg|m|Rectangular|p2mm|(1) 1; (2) b 0,y|(2)|0 <= x <= 1/2; 0 <= y <= 1|2 a 1 x,y;-x,y+1/2
5|cm|m|Rectangular|c2mm|(1) 1; (2) m 0,y|t(1/2,1/2); (2)|0 <= x <= 1/2; 0 <= y <= 1/2|4 b 1 x,y;-x,y / 2 a .m. 0,y
6|p2mm|2mm|Rectangular|p2mm|(1) 1; (2) 2 0,0; (3) m 0,y; (4) m x,0|(2); (3)|0 <= x <= 1/2; 0 <= y <= 1/2|4 i 1 x,y;-x,-y;-x,y;x,-y / 2 h .m. 1/2,y;1/2,-y / 2 g .m. 0,y;0,-y / 2 f ..m x,1/2;-x,1/2 / 2 e ..m x,0;-x,0 / 1 d 2mm 1/2,1/2 / 1 c 2mm 1/2,0 / 1 b 2mm 0,1/2 / 1 a 2mm 0,0
7|p2mg|2mm|Rectangular|p2mm|(1) 1; (2) 2 0,0; (3) m 1/4,y; (4) a x,0|(2); (3)|0 <= x <= 1/4; 0 <= y <= 1|4 d 1 x,y;-x,-y;-x+1/2,y;x+1/2,-y / 2 c .m. 1/4,y;3/4,-y / 2 b 2.. 0,1/2;1/2,1/2 / 2 a 2.. 0,0;1/2,0
8|p2gg|2mm|Rectangular|p2mm|(1) 1; (2) 2 0,0; (3) b 1/4,y; (4) a x,1/4|(2); (3)|0 <= x <= 1/2; 0 <= y <= 1/2|4 c 1 x,y;-x,-y;-x+1/2,y+1/2;x+1/2,-y+1/2 / 2 b 2.. 1/2,0;0,1/2 / 2 a 2.. 0,0;1/2,1/2
9|c2mm|2mm|Rectangular|c2mm|(1) 1; (2) 2 0,0; (3) m 0,y; (4) m x,0|t(1/2,1/2); (2); (3)|0 <= x <= 1/4; 0 <= y <= 1/2|8 f 1 x,y;-x,-y;-x,y;x,-y / 4 e .m. 0,y;0,-y / 4 d ..m x,0;-x,0 / 4 c 2.. 1/4,1/4;3/4,1/4 / 2 b 2mm 0,1/2 / 2 a 2mm 0,0
10|p4|4|Square|p4|(1) 1; (2) 2 0,0; (3) 4+ 0,0; (4) 4- 0,0|(2); (3)|0 <= x <= 1/2; 0 <= y <= 1/2|4 d 1 x,y;-x,-y;-y,x;y,-x / 2 c 2.. 1/2,0;0,1/2 / 1 b 4.. 1/2,1/2 / 1 a 4.. 0,0
11|p4mm|4mm|Square|p4mm|(1) 1; (2) 2 0,0; (3) 4+ 0,0; (4) 4- 0,0; (5) m 0,y; (6) m x,0; (7) m x,x; (8) m x,-x|(2); (3); (5)|0 <= x <= 1/2; 0 <= y <= 1/2; x <= y|8 g 1 x,y;-x,-y;-y,x;y,-x;-x,y;x,-y;y,x;-y,-x / 4 f ..m x,x;-x,-x;-x,x;x,-x / 4 e .m. x,1/2;-x,1/2;1/2,x;1/2,-x / 4 d .m. x,0;-x,0;0,x;0,-x / 2 c 2mm. 1/2,0;0,1/2 / 1 b 4mm 1/2,1/2 / 1 a 4mm 0,0
12|p4gm|4mm|Square|p4mm|(1) 1; (2) 2 0,0; (3) 4+ 0,0; (4) 4- 0,0; (5) b 1/4,y; (6) a x,1/4; (7) g(1/2,1/2) x,x; (8) m x+1/2,-x|(2); (3); (5)|0 <= x <= 1/2; 0 <= y <= 1/2; y <= 1/2 - x|8 d 1 x,y;-x,-y;-y,x;y,-x;-x+1/2,y+1/2;x+1/2,-y+1/2;y+1/2,x+1/2;-y+1/2,-x+1/2 / 4 c ..m x,x+1/2;-x,-x+1/2;-x+1/2,x;x+1/2,-x / 2 b 2.mm 1/2,0;0,1/2 / 2 a 4.. 0,0;1/2,1/2
13|p3|3|Hexagonal|p6|(1) 1; (2) 3+ 0,0; (3) 3- 0,0|(2)|0 <= x <= 2/3; 0 <= y <= 2/3; x <= (1 + y)/2; y <= min(1 - x, (1 + x)/2)|3 d 1 x,y;-y,x-y;-x+y,-x / 1 c 3.. 2/3,1/3 / 1 b 3.. 1/3,2/3 / 1 a 3.. 0,0
14|p3m1|3m|Hexagonal|p6mm|(1) 1; (2) 3+ 0,0; (3) 3- 0,0; (4) m x,-x; (5) m x,2x; (6) m 2x,x|(2); (4)|0 <= x <= 2/3; 0 <= y <= 2/3; x <= 2y; y <= min(1 - x, 2x)|6 e 1 x,y;-y,x-y;-x+y,-x;-y,-x;-x+y,y;x,x-y / 3 d .m. x,-x;x,2x;-2x,-x / 1 c 3m. 2/3,1/3 / 1 b 3m. 1/3,2/3 / 1 a 3m. 0,0
15|p31m|3m|Hexagonal|p6mm|(1) 1; (2) 3+ 0,0; (3) 3- 0,0; (4) m x,x; (5) m x,0; (6) m 0,y|(2); (4)|0 <= x <= 2/3; 0 <= y <= 1/2; x <= (1 + y)/2; y <= min(1 - x, x)|6 d 1 x,y;-y,x-y;-x+y,-x;y,x;x-y,-y;-x,-x+y / 3 c ..m x,0;0,x;-x,-x / 2 b 3.. 1/3,2/3;2/3,1/3 / 1 a 3.m 0,0
16|p6|6|Hexagonal|p6|(1) 1; (2) 3+ 0,0; (3) 3- 0,0; (4) 2 0,0; (5) 6- 0,0; (6) 6+ 0,0|(2); (4)|0 <= x <= 2/3; 0 <= y <= 1/2; x <= (1 + y)/2; y <= min(1 - x, x)|6 d 1 x,y;-y,x-y;-x+y,-x;-x,-y;y,-x+y;x-y,x / 3 c 2.. 1/2,0;0,1/2;1/2,1/2 / 2 b 3.. 1/3,2/3;2/3,1/3 / 1 a 6.. 0,0
17|p6mm|6mm|Hexagonal|p6mm|(1) 1; (2) 3+ 0,0; (3) 3- 0,0; (4) 2 0,0; (5) 6- 0,0; (6) 6+ 0,0; (7) m x,-x; (8) m x,2x; (9) m 2x,x; (10) m x,x; (11) m x,0; (12) m 0,y|(2); (4); (7)|0 <= x <= 2/3; 0 <= y <= 1/3; x <= (1 + y)/2; y <= x/2|12 f 1 x,y;-y,x-y;-x+y,-x;-x,-y;y,-x+y;x-y,x;-y,-x;-x+y,y;x,x-y;y,x;x-y,-y;-x,-x+y / 6 e .m. x,-x;x,2x;-2x,-x;-x,x;-x,-2x;2x,x / 6 d ..m x,0;0,x;-x,-x;-x,0;0,-x;x,x / 3 c 2mm 1/2,0;0,1/2;1/2,1/2 / 2 b 3m. 1/3,2/3;2/3,1/3 / 1 a 6mm 0,0
`;

/** The symmetry operations of the (1/2,1/2)+ sets of the centred plane groups (ITA 2016,
 * pp. 180 and 184). */
export const CENTRED_SETS = {
  cm: '(1) t(1/2,1/2); (2) b 1/4,y',
  c2mm: '(1) t(1/2,1/2); (2) 2 1/4,1/4; (3) b 1/4,y; (4) a x,1/4',
};

/** The vertices of the asymmetric units that ITA 2016 prints for the hexagonal plane groups. */
export const VERTICES = {
  p3: '0,0; 1/2,0; 2/3,1/3; 1/3,2/3; 0,1/2',
  p3m1: '0,0; 2/3,1/3; 1/3,2/3',
  p31m: '0,0; 1/2,0; 2/3,1/3; 1/2,1/2',
  p6: '0,0; 1/2,0; 2/3,1/3; 1/2,1/2',
  p6mm: '0,0; 1/2,0; 2/3,1/3',
};

/** The frieze groups (ITC Vol. E Part 2). */
export const FRIEZE_GROUPS = `
1|p1|1|Oblique|p2|(1) 1|none|0 <= x <= 1|1 a 1 x,y
2|p211|2|Oblique|p211|(1) 1; (2) 2 0,0|(2)|0 <= x <= 1/2|2 c 1 x,y;-x,-y / 1 b 2 1/2,0 / 1 a 2 0,0
3|p1m1|m|Rectangular|p2mm|(1) 1; (2) m 0,y|(2)|0 <= x <= 1/2|2 c 1 x,y;-x,y / 1 b .m. 1/2,y / 1 a .m. 0,y
4|p11m|m|Rectangular|p2mm|(1) 1; (2) m x,0|(2)|0 <= x <= 1; 0 <= y|2 b 1 x,y;x,-y / 1 a ..m x,0
5|p11g|m|Rectangular|p2mm|(1) 1; (2) g x,0|(2)|0 <= x <= 1; 0 <= y|2 a 1 x,y;x+1/2,-y
6|p2mm|2mm|Rectangular|p2mm|(1) 1; (2) 2 0,0; (3) m 0,y; (4) m x,0|(2); (3)|0 <= x <= 1/2; 0 <= y|4 f 1 x,y;-x,-y;-x,y;x,-y / 2 e .m. 1/2,y;1/2,-y / 2 d .m. 0,y;0,-y / 2 c ..m x,0;-x,0 / 1 b 2mm 1/2,0 / 1 a 2mm 0,0
7|p2mg|2mm|Rectangular|p2mm|(1) 1; (2) 2 0,0; (3) m 1/4,y; (4) g x,0|(2); (3)|0 <= x <= 1/4|4 c 1 x,y;-x,-y;-x+1/2,y;x+1/2,-y / 2 b .m. 1/4,y;3/4,-y / 2 a 2.. 0,0;1/2,0
`;

/** The line groups (Litvin 2007, Table 3-1D; ITA 2016 § 2.1.3.16, p. 172). */
export const LINE_GROUPS = `
1|p1|1|||(1) 1|none|0 <= x <= 1|1 a 1 x
2|pm|m|||(1) 1; (2) m 0|(2)|0 <= x <= 1/2|2 c 1 x;-x / 1 b m 1/2 / 1 a m 0
`;

/** The groups of a table: `{ number, symbol, pointGroup, system, patterson, operations,
 * generators, unit, positions }`, an operation `{ symbol, location }`, a position `{
 * multiplicity, letter, site, coordinates }`. */
export function groups(table) {
  return table
    .trim()
    .split('\n')
    .map((line) => {
      const [number, symbol, pointGroup, system, patterson, ops, generators, unit, positions] = line.split('|');
      return {
        number: Number(number),
        symbol,
        pointGroup,
        system,
        patterson,
        operations: operationsOf(ops),
        generators: generators === 'none' ? [] : generators.split('; '),
        unit,
        positions: positions.split(' / ').map((p) => {
          const [multiplicity, letter, site, coordinates] = p.split(' ');
          return { multiplicity: Number(multiplicity), letter, site, coordinates: coordinates.split(';') };
        }),
      };
    });
}

/** The operations of a printed list of symmetry operations: `{ symbol, location }`, the symbol
 * `1`, `t(1/2,1/2)`, `2`, `4+`, `m`, `a`, `g(1/2,1/2)`, … and the location, if any. */
export function operationsOf(text) {
  return text.split('; ').map((op) => {
    const [, symbol, location] = /^\(\d+\) (\S+)(?: (\S+))?$/.exec(op);
    return { symbol, location };
  });
}

/** The kind of an operation of the crate that a printed symbol names. */
export function kindOf(symbol) {
  if (symbol === '1') return 'Identity';
  if (symbol.startsWith('t(')) return 'Translation';
  if (symbol === 'm') return 'Reflection';
  if (/^[abg]/.test(symbol)) return 'GlideReflection';
  return 'Rotation';
}

/** The point group of the site, an oriented site-symmetry symbol without its dots (`2mm.`, `.m.`,
 * `2.mm`, `3.m`). */
export function siteGroup(site) {
  return site.replaceAll('.', '');
}

/** The Wyckoff positions of the plane point groups by the symbol of their setting (ITA 2016
 * Table 3.2.3.1), one per line, `setting|multiplicity letter site-symmetry coordinates;…`. */
export const PLANE_POINT_POSITIONS = `
1|1 a 1 x,y
2|2 a 1 x,y;-x,-y
2|1 o 2 0,0
m|2 b 1 x,y;-x,y
m|1 a .m. 0,y
2mm|4 c 1 x,y;-x,-y;-x,y;x,-y
2mm|2 b .m. 0,y;0,-y
2mm|2 a ..m x,0;-x,0
2mm|1 o 2mm 0,0
4|4 a 1 x,y;-x,-y;-y,x;y,-x
4|1 o 4.. 0,0
4mm|8 c 1 x,y;-x,-y;-y,x;y,-x;-x,y;x,-y;y,x;-y,-x
4mm|4 b ..m x,x;-x,-x;-x,x;x,-x
4mm|4 a .m. x,0;-x,0;0,x;0,-x
4mm|1 o 4mm 0,0
3|3 a 1 x,y;-y,x-y;-x+y,-x
3|1 o 3.. 0,0
3m1|6 b 1 x,y;-y,x-y;-x+y,-x;-y,-x;-x+y,y;x,x-y
3m1|3 a .m. x,-x;x,2x;-2x,-x
3m1|1 o 3m. 0,0
31m|6 b 1 x,y;-y,x-y;-x+y,-x;y,x;x-y,-y;-x,-x+y
31m|3 a ..m x,0;0,x;-x,-x
31m|1 o 3.m 0,0
6|6 a 1 x,y;-y,x-y;-x+y,-x;-x,-y;y,-x+y;x-y,x
6|1 o 6.. 0,0
6mm|12 c 1 x,y;-y,x-y;-x+y,-x;-x,-y;y,-x+y;x-y,x;-y,-x;-x+y,y;x,x-y;y,x;x-y,-y;-x,-x+y
6mm|6 b .m. x,-x;x,2x;-2x,-x;-x,x;-x,-2x;2x,x
6mm|6 a ..m x,0;0,x;-x,-x;-x,0;0,-x;x,x
6mm|1 o 6mm 0,0
`;

/** Wyckoff positions of crystal classes (ITA 2016 Table 3.2.3.2), as `PLANE_POINT_POSITIONS`; of
 * m-3m the last two. */
export const CLASS_POSITIONS = `
4mm|8 d 1 x,y,z;-x,-y,z;-y,x,z;y,-x,z;x,-y,z;-x,y,z;-y,-x,z;y,x,z
4mm|4 c .m. x,0,z;-x,0,z;0,x,z;0,-x,z
4mm|4 b ..m x,x,z;-x,-x,z;-x,x,z;x,-x,z
4mm|1 a 4mm 0,0,z
-42m|8 d 1 x,y,z;-x,-y,z;y,-x,-z;-y,x,-z;-x,y,-z;x,-y,-z;-y,-x,z;y,x,z
-42m|4 c ..m x,x,z;-x,-x,z;x,-x,-z;-x,x,-z
-42m|4 b .2. x,0,0;-x,0,0;0,-x,0;0,x,0
-42m|2 a 2.mm 0,0,z;0,0,-z
-42m|1 o -42m 0,0,0
m-3m|6 a 4m.m x,0,0;-x,0,0;0,x,0;0,-x,0;0,0,x;0,0,-x
m-3m|1 o m-3m 0,0,0
`;

/** The face forms of crystal classes (ITA 2016 Table 3.2.3.2, the Miller indices of the last
 * column), one per line, `setting|multiplicity letter site-symmetry indices`: of 4mm and m-3m,
 * pp. 750 and 769. */
export const CLASS_FACES = `
4mm|8 d 1 h,k,l
4mm|4 c .m. h,0,l
4mm|4 b ..m h,h,l
4mm|1 a 4mm 0,0,1
m-3m|48 f 1 h,k,l
m-3m|24 e ..m h,h,l
m-3m|24 d m.. 0,k,l
m-3m|12 c m.m2 0,1,1
m-3m|8 b .3m 1,1,1
m-3m|6 a 4m.m 1,0,0
`;

/** The positions of a table of point groups, by the symbol of their setting, in printed order. */
export function pointPositions(table) {
  const found = new Map();
  for (const line of table.trim().split('\n')) {
    const [setting, position] = line.split('|');
    const [multiplicity, letter, site, coordinates] = position.split(' ');
    if (!found.has(setting)) found.set(setting, []);
    found.get(setting).push({ multiplicity: Number(multiplicity), letter, site, coordinates: coordinates.split(';') });
  }
  return found;
}

/** The tensor properties of the noncentrosymmetric crystal classes (ITA 2016 Table 3.2.2.1,
 * p. 738), one per line, `class|pyroelectricity|piezoelectricity|optical activity`: the number of
 * independent components printed in parentheses, `-` where the property is forbidden. The classes
 * as printed, `-62m` the class -6m2 in the orientation the table names. */
export const ACENTRIC_CLASSES = `
1|3|18|6
2|1|8|4
m|2|10|2
222|-|3|3
mm2|1|5|1
4|1|4|2
-4|-|4|2
422|-|1|2
4mm|1|3|-
-42m|-|2|1
3|1|6|2
32|-|2|2
3m|1|4|-
6|1|4|2
-6|-|2|-
622|-|1|2
6mm|1|3|-
-62m|-|1|-
23|-|1|1
432|-|-|1
-43m|-|1|-
`;

/** The numbers of independent components of the fourth-rank tensors of the crystal classes (ITC
 * Vol. D § 1.1.4.10.6, pp. 27–29), one per line, `classes|p|c`: p of a tensor with both index
 * pairs symmetric (p_αβ, π_αβ, Q_αβ), c of one whose pairs are also interchangeable (c_αβ, s_αβ).
 * The classes as printed, `2mm` the class mm2, `4/mm` 4/mmm, `-62m` -6m2, `6/mm` 6/mmm; the
 * section 1.1.4.10.6.7 (i) prints "3m" in the cubic system, a misprint for m-3, written so here. */
export const RANK_4_COUNTS = `
-1 1|36|21
2/m 2 m|20|13
mmm 2mm 222|12|9
3 -3|12|7
32 3m -3m|8|6
4 -4 4/m|10|7
422 4mm -42m 4/mm|7|6
6 -6 6/m|8|5
622 6mm -62m 6/mm|6|5
23 m-3|4|3
432 -43m m-3m|3|3
`;

/** The lines of a table of `|`-separated fields. */
export function lines(table) {
  return table.trim().split('\n').map((line) => line.split('|'));
}
