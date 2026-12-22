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
//   (`references/itc/vol-d-table-1.1.4.10.6-rank-4-counts.md`);
// - ITC Vol. D (2013) Table 1.5.2.3, the 90 magnetic point groups of types 2 and 3, pp. 111–112
//   (`references/itc/vol-d-table-1.5.2.3.md`), Table 1.5.2.4, the groups that admit
//   ferromagnetism, p. 113 (`references/itc/vol-d-table-1.5.2.4.md`), and Table 1.5.8.1, the forms
//   of the magnetoelectric tensor, p. 139 (`references/itc/vol-d-table-1.5.8.1.md`);
// - D. B. Litvin, _Magnetic Space Groups_ (2007), the positions of P6'm'm (No. 183.3.1417) with
//   their magnetic moments (`references/litvin/magnetic-space-groups-2007-positions.md`);
// - ITA 2006 Part 7, the operations (1) to (12) of the general position of P6₃/mmc, p. 601
//   (`references/itc/vol-a-2006-space-group-operations.md`), and ITA 2016 Table 2.1.1.2, the
//   centrings of space, p. 144 (`references/itc/vol-a-2016-table-2.1.1.2.md`).
//
// A line is `number|symbol|point group|system|Patterson symmetry|symmetry operations|generators
// selected|asymmetric unit|positions`, the positions `multiplicity letter site-symmetry
// coordinates;…` separated by ` / `, the coordinates of a centred group those of the (0,0)+ set;
// the asymmetric unit of `p1` of the line, which Litvin prints with z, is written with x.

/** The operations (1) to (12) of the general position of P6₃/mmc, No. 194 (ITA 2006 Part 7,
 * p. 601). */
export const GENERAL_POSITION_194 = `
x,y,z; -y,x-y,z; -x+y,-x,z; -x,-y,z+1/2; y,-x+y,z+1/2; x-y,x,z+1/2; y,x,-z; x-y,-y,-z;
-x,-x+y,-z; -y,-x,-z+1/2; -x+y,y,-z+1/2; x,x-y,-z+1/2
`.trim().split(/;\s/);

/** The lattice points of the centred cells of space (ITA 2016 Table 2.1.1.2, p. 144). */
export const CENTRINGS = `
0, 0, 0; 1/2, 1/2, 0; 0, 1/2, 1/2; 1/2, 0, 1/2; 1/2, 1/2, 1/2; 2/3, 1/3, 1/3; 1/3, 2/3, 2/3;
1/3, 2/3, 1/3; 2/3, 1/3, 2/3; 2/3, 1/3, 0; 1/3, 2/3, 0
`.trim().split(/;\s/);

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
export function siteSymmetryGroup(site) {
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
 * pairs symmetric (p_αβ, π_αβ, Q_αβ), c of one whose pairs are also exchangeable (c_αβ, s_αβ).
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

/** The 90 magnetic point groups of types 2 and 3 of ITC Vol. D Table 1.5.2.3 (pp. 111–112), the
 * groups without time reversal and the black-and-white ones, one per line,
 * `Schoenflies|Shubnikov|short|full|operators`, as `references/itc/vol-d-table-1.5.2.3.md`
 * transcribes them: in the Shubnikov symbol an underlined element written with a leading `_`, a
 * leading `-` an overbar, `.` the centred dot; `n(op)` n operations, `±` two. */
export const MAGNETIC_GROUPS = `
C1|1|1|1|1
Ci|-2|-1|-1|1, -1
Ci(C1)|_-2|-1'|-1'|1, -1'
C2|2|2|1 2 1|1, 2_y
C2(C1)|_2|2'|1 2' 1|1, 2'_y
Cs|m|m|1 m 1|1, m_y
Cs(C1)|_m|m'|1 m' 1|1, m'_y
C2h|2:m|2/m|1 2/m 1|1, -1, 2_y, m_y
C2h(Ci)|_2:_m|2'/m'|1 2'/m' 1|1, -1, 2'_y, m'_y
C2h(C2)|2:_m|2/m'|1 2/m' 1|1, 2_y, -1', m'_y
C2h(Cs)|_2:m|2'/m|1 2'/m 1|1, m_y, -1', 2'_y
D2|2:2|222|2 2 2|1, 2_x, 2_y, 2_z
D2(C2)|2:_2|2'2'2|2' 2' 2|1, 2_z, 2'_x, 2'_y
C2v|2.m|mm2|m m 2|1, 2_z, m_x, m_y
C2v(C2)|2._m|m'm'2|m' m' 2|1, 2_z, m'_x, m'_y
C2v(Cs)|_2.m|2'm'm|2' m' m|1, m_z, 2'_x, m'_y
D2h|m.2:m|mmm|2/m 2/m 2/m|1, -1, 2_x, 2_y, 2_z, m_x, m_y, m_z
D2h(C2h)|_m.2:m|mm'm'|2/m 2'/m' 2'/m'|1, -1, 2_x, m_x, 2'_y, 2'_z, m'_y, m'_z
D2h(D2)|_m.2:_m|m'm'm'|2/m' 2/m' 2/m'|1, 2_x, 2_y, 2_z, -1', m'_x, m'_y, m'_z
D2h(C2v)|m.2:_m|mmm'|2'/m 2'/m 2/m'|1, 2_z, m_x, m_y, -1', 2'_x, 2'_y, m'_z
C4|4|4|4|1, 2_z, ±4_z
C4(C2)|_4|4'|4'|1, 2_z, ±4'_z
S4|-4|-4|-4|1, 2_z, ±-4_z
S4(C2)|_-4|-4'|-4'|1, 2_z, ±-4'_z
C4h|4:m|4/m|4/m|1, -1, 2_z, m_z, ±4_z, ±-4_z
C4h(C2h)|_4:m|4'/m|4'/m|1, -1, 2_z, m_z, ±4'_z, ±-4'_z
C4h(C4)|4:_m|4/m'|4/m'|1, 2_z, ±4_z, -1', m'_z, ±-4'_z
C4h(S4)|_4:_m|4'/m'|4'/m'|1, 2_z, ±-4_z, -1', m'_z, ±4'_z
D4|4:2|422|4 2 2|1, 2_x, 2_y, 2_z, 2_xy, 2_-xy, ±4_z
D4(D2)|_4:2|4'22'|4' 2 2'|1, 2_x, 2_y, 2_z, 2'_xy, 2'_-xy, ±4'_z
D4(C4)|4:_2|42'2'|4 2' 2'|1, 2_z, ±4_z, 2'_x, 2'_y, 2'_xy, 2'_-xy
C4v|4.m|4mm|4 m m|1, 2_z, m_x, m_y, m_xy, m_-xy, ±4_z
C4v(C2v)|_4.m|4'mm'|4' m m'|1, 2_z, m_x, m_y, m'_xy, m'_-xy, ±4'_z
C4v(C4)|4._m|4m'm'|4 m' m'|1, 2_z, ±4_z, m'_x, m'_y, m'_xy, m'_-xy
D2d|-4.m|-42m|-4 2 m|1, 2_x, 2_y, 2_z, m_xy, m_-xy, ±-4_z
D2d(D2)|_-4._m|-4'2m'|-4' 2 m'|1, 2_x, 2_y, 2_z, m'_xy, m'_-xy, ±-4'_z
D2d(C2v)|_-4.m|-4'm2'|-4' m 2'|1, 2_z, m_x, m_y, 2'_xy, 2'_-xy, ±-4'_z
D2d(S4)|-4._m|-42'm'|-4 2' m'|1, 2_z, ±-4_z, 2'_x, 2'_y, m'_xy, m'_-xy
D4h|m.4:m|4/mmm|4/m 2/m 2/m|1, -1, 2_x, 2_y, 2_z, 2_xy, 2_-xy, m_x, m_y, m_z, m_xy, m_-xy, ±4_z, ±-4_z
D4h(D2h)|m._4:m|4'/mmm'|4'/m 2/m 2'/m'|1, -1, 2_x, 2_y, 2_z, m_x, m_y, m_z, 2'_xy, 2'_-xy, m'_xy, m'_-xy, ±4'_z, ±-4'_z
D4h(C4h)|_m.4:m|4/mm'm'|4/m 2'/m' 2'/m'|1, -1, 2_z, m_z, ±4_z, ±-4_z, 2'_x, 2'_y, 2'_xy, 2'_-xy, m'_x, m'_y, m'_xy, m'_-xy
D4h(D4)|_m.4:_m|4/m'm'm'|4/m' 2/m' 2/m'|1, 2_x, 2_y, 2_z, 2_xy, 2_-xy, ±4_z, -1', m'_x, m'_y, m'_z, m'_xy, m'_-xy, ±-4'_z
D4h(C4v)|m.4:_m|4/m'mm|4/m' 2'/m 2'/m|1, 2_z, m_x, m_y, m_xy, m_-xy, ±4_z, -1', 2'_x, 2'_y, 2'_xy, 2'_-xy, m'_z, ±-4'_z
D4h(D2d)|m._4:_m|4'/m'm'm|4'/m' 2/m' 2'/m|1, 2_x, 2_y, 2_z, m_xy, m_-xy, ±-4_z, -1', 2'_xy, 2'_-xy, m'_x, m'_y, m'_z, ±4'_z
C3|3|3|3|1, ±3_z
S6|-6|-3|-3|1, -1, ±3_z, ±-3_z
S6(C3)|_-6|-3'|-3'|1, ±3_z, -1', ±-3'_z
D3|3:2|32|3 2 1|1, 3(2_⊥), ±3_z
D3(C3)|3:_2|32'|3 2' 1|1, ±3_z, 3(2'_⊥)
C3v|3.m|3m|3 m 1|1, 3(m_⊥), ±3_z
C3v(C3)|3._m|3m'|3 m' 1|1, ±3_z, 3(m'_⊥)
D3d|-6.m|-3m|-3 2/m 1|1, -1, 3(2_⊥), 3(m_⊥), ±3_z, ±-3_z
D3d(S6)|-6._m|-3m'|-3 2'/m' 1|1, -1, ±3_z, ±-3_z, 3(2'_⊥), 3(m'_⊥)
D3d(D3)|_-6._m|-3'm'|-3' 2/m' 1|1, 3(2_⊥), ±3_z, -1', 3(m'_⊥), ±-3'_z
D3d(C3v)|_-6.m|-3'm|-3' 2'/m 1|1, 3(m_⊥), ±3_z, -1', 3(2'_⊥), ±-3'_z
C6|6|6|6|1, 2_z, ±3_z, ±6_z
C6(C3)|_6|6'|6'|1, ±3_z, 2'_z, ±6'_z
C3h|3:m|-6|-6|1, m_z, ±3_z, ±-6_z
C3h(C3)|3:_m|-6'|-6'|1, ±3_z, m'_z, ±-6'_z
C6h|6:m|6/m|6/m|1, -1, 2_z, m_z, ±3_z, ±-3_z, ±6_z, ±-6_z
C6h(S6)|_6:_m|6'/m'|6'/m'|1, -1, ±3_z, ±-3_z, 2'_z, m'_z, ±6'_z, ±-6'_z
C6h(C6)|6:_m|6/m'|6/m'|1, 2_z, ±3_z, ±6_z, -1', m'_z, ±-3'_z, ±-6'_z
C6h(C3h)|_6:m|6'/m|6'/m|1, m_z, ±3_z, ±-6_z, -1', 2'_z, ±-3'_z, ±6'_z
D6|6:2|622|6 2 2|1, 6(2_⊥), 2_z, ±3_z, ±6_z
D6(D3)|_6:2|6'22'|6' 2 2'|1, 3(2_⊥), ±3_z, 3(2'_⊥), 2'_z, ±6'_z
D6(C6)|6:_2|62'2'|6 2' 2'|1, 2_z, ±3_z, ±6_z, 6(2'_⊥)
C6v|6.m|6mm|6 m m|1, 2_z, 6(m_⊥), ±3_z, ±6_z
C6v(C3v)|_6.m|6'mm'|6' m m'|1, 3(m_⊥), ±3_z, 2'_z, 3(m'_⊥), ±6'_z
C6v(C6)|6._m|6m'm'|6 m' m'|1, 2_z, ±3_z, ±6_z, 6(m'_⊥)
D3h|m.3:m|-6m2|-6 m 2|1, 3(2_⊥), 3(m_⊥), m_z, ±3_z, ±-6_z
D3h(D3)|_m.3:_m|-6'2m'|-6' 2 m'|1, 3(2_⊥), ±3_z, 3(m'_⊥), m'_z, ±-6'_z
D3h(C3v)|m.3:_m|-6'm2'|-6' m 2'|1, 3(m_⊥), ±3_z, 3(2'_⊥), m'_z, ±-6'_z
D3h(C3h)|_m.3:m|-6m'2'|-6 m' 2'|1, m_z, ±3_z, ±-6_z, 3(2'_⊥), 3(m'_⊥)
D6h|m.6:m|6/mmm|6/m 2/m 2/m|1, -1, 6(2_⊥), 2_z, 6(m_⊥), m_z, ±3_z, ±-3_z, ±6_z, ±-6_z
D6h(D3d)|m._6:_m|6'/m'mm'|6'/m' 2/m 2'/m'|1, -1, 3(2_⊥), 3(m_⊥), ±3_z, ±-3_z, 3(2'_⊥), 2'_z, 3(m'_⊥), m'_z, ±6'_z, ±-6'_z
D6h(C6h)|_m.6:m|6/mm'm'|6/m 2'/m' 2'/m'|1, -1, 2_z, m_z, ±3_z, ±-3_z, ±6_z, ±-6_z, 6(2'_⊥), 6(m'_⊥)
D6h(D6)|_m.6:_m|6/m'm'm'|6/m' 2/m' 2/m'|1, 6(2_⊥), 2_z, ±3_z, ±6_z, -1', 6(m'_⊥), m'_z, ±-3'_z, ±-6'_z
D6h(C6v)|m.6:_m|6/m'mm|6/m' 2'/m 2'/m|1, 2_z, 6(m_⊥), ±3_z, ±6_z, -1', 6(2'_⊥), m'_z, ±-3'_z, ±-6'_z
D6h(D3h)|m._6:m|6'/mmm'|6'/m 2'/m 2/m'|1, 3(2_⊥), 3(m_⊥), m_z, ±3_z, ±-6_z, -1', 3(2'_⊥), 2'_z, 3(m'_⊥), ±-3'_z, ±6'_z
T|3/2|23|2 3|1, 3(2), 4(±3)
Th|-6/2|m-3|2/m -3|1, -1, 3(2), 3(m), 4(±3), 4(±-3)
Th(T)|_-6/2|m'-3'|2/m' -3'|1, 3(2), 4(±3), -1', 3(m'), 4(±-3')
O|3/4|432|4 3 2|1, 9(2), 4(±3), 3(±4)
O(T)|3/_4|4'32'|4' 3 2'|1, 3(2), 4(±3), 6(2'), 3(±4')
Td|3/-4|-43m|-4 3 m|1, 3(2), 6(m), 4(±3), 3(±-4)
Td(T)|3/_-4|-4'3m'|-4' 3 m'|1, 3(2), 4(±3), 6(m'), 3(±-4')
Oh|-6/4|m-3m|4/m -3 2/m|1, -1, 9(2), 9(m), 4(±3), 4(±-3), 3(±4), 3(±-4)
Oh(Th)|-6/_4|m-3m'|4'/m -3 2'/m'|1, -1, 3(2), 3(m), 4(±3), 4(±-3), 6(2'), 6(m'), 3(±4'), 3(±-4')
Oh(O)|_-6/4|m'-3'm'|4/m' -3' 2/m'|1, 9(2), 4(±3), 3(±4), -1', 9(m'), 4(±-3'), 3(±-4')
Oh(Td)|_-6/_4|m'-3'm|4'/m' -3' 2'/m|1, 3(2), 6(m), 4(±3), 3(±-4), -1', 6(2'), 3(m'), 4(±-3'), 3(±4')
`;

/** The 31 magnetic point groups that admit ferromagnetism (ITC Vol. D Table 1.5.2.4, p. 113), by
 * their Hermann–Mauguin symbols, one per line, `symbol|direction of M_s`. */
export const FERROMAGNETIC_GROUPS = `
1|Any
-1|Any
2|∥ 2
2'|⊥ 2'
m|⊥ m
m'|∥ m'
2/m|∥ 2
2'/m'|∥ m'
22'2'|∥ 2
m'm'2|∥ 2
m'm2'|⊥ m
mm'm'|⊥ m
4|∥ 4
-4|∥ -4
4/m|∥ 4
42'2'|∥ 4
4m'm'|∥ 4
-42'm'|∥ -4
4/mm'm'|∥ 4
3|∥ 3
-3|∥ 3
32'|∥ 3
3m'|∥ 3
-3m'|∥ 3
6|∥ 6
-6|∥ -6
6/m|∥ 6
62'2'|∥ 6
6m'm'|∥ 6
-6m'2'|∥ -6
6/mm'm'|∥ 6
`;

/** The 58 magnetic point groups that admit the linear magnetoelectric effect (ITC Vol. D Table
 * 1.5.8.1, p. 139), one per line, `block|symbol`, the symbol as printed with the further
 * orientations in brackets; and the matrix of α_ij of each block, `block|row 1|row 2|row 3`. */
export const MAGNETOELECTRIC_GROUPS = `
1|1
1|-1'
2|2 (= 121)
2|m' (= 1m'1)
2|2/m' (= 1 2/m' 1)
3|m (= 1m1)
3|2' (= 12'1)
3|2'/m (= 1 2'/m 1)
4|222
4|m'm'2 [2m'm', m'2m']
4|m'm'm'
5|mm2
5|2'2'2
5|2'mm' [m2'm']
5|mmm'
6|4
6|-4'
6|4/m'
6|3
6|-3'
6|6
6|-6'
6|6/m'
7|-4
7|4'
7|4'/m'
8|422
8|4m'm'
8|-4'2m' [-4'm'2]
8|4/m'm'm'
8|32
8|3m'
8|-3'm'
8|622
8|6m'm'
8|-6'm'2 [-6'2m']
8|6/m'm'm'
9|4mm
9|42'2'
9|-4'2'm [-4'm2']
9|4/m'mm
9|3m
9|32'
9|-3'm
9|6mm
9|62'2'
9|-6'm2' [-6'2'm]
9|6/m'mm
10|-42m
10|-4m'2'
10|4'22'
10|4'm'm
10|4'/m'm'm
11|23
11|m'-3'
11|432
11|-4'3m'
11|m'-3'm'
`;

export const MAGNETOELECTRIC_MATRICES = `
1|a11 a12 a13|a21 a22 a23|a31 a32 a33
2|a11 0 a13|0 a22 0|a31 0 a33
3|0 a12 0|a21 0 a23|0 a32 0
4|a11 0 0|0 a22 0|0 0 a33
5|0 a12 0|a21 0 0|0 0 0
6|a11 a12 0|-a12 a11 0|0 0 a33
7|a11 a12 0|a12 -a11 0|0 0 0
8|a11 0 0|0 a11 0|0 0 a33
9|0 a12 0|-a12 0 0|0 0 0
10|a11 0 0|0 -a11 0|0 0 0
11|a11 0 0|0 a11 0|0 0 a11
`;

/** The positions of P6'm'm (Litvin 2007, No. 183.3.1417) whose coordinates have no constant term,
 * those of the magnetic point group 6'm'm with the same coordinates, site symmetry and moments, one
 * coordinate per line, `position|site symmetry|coordinates|moment`, the moment along a, b, c. */
export const LITVIN_6PMPM = `
12 f|1|x,y,z|[u,v,w]
12 f|1|-y,x-y,z|[-v,u-v,w]
12 f|1|-x+y,-x,z|[-u+v,-u,w]
12 f|1|-x,-y,z|[u,v,-w]
12 f|1|y,-x+y,z|[-v,u-v,-w]
12 f|1|x-y,x,z|[-u+v,-u,-w]
12 f|1|-y,-x,z|[-v,-u,w]
12 f|1|-x+y,y,z|[-u+v,v,w]
12 f|1|x,x-y,z|[u,u-v,w]
12 f|1|y,x,z|[-v,-u,-w]
12 f|1|x-y,-y,z|[-u+v,v,-w]
12 f|1|-x,-x+y,z|[u,u-v,-w]
6 e|.m'.|x,-x,z|[u,-u,w]
6 e|.m'.|x,2x,z|[u,2u,w]
6 e|.m'.|-2x,-x,z|[-2u,-u,w]
6 e|.m'.|-x,x,z|[u,-u,-w]
6 e|.m'.|-x,-2x,z|[u,2u,-w]
6 e|.m'.|2x,x,z|[-2u,-u,-w]
6 d|..m|x,0,z|[u,2u,0]
6 d|..m|0,x,z|[-2u,-u,0]
6 d|..m|-x,-x,z|[u,-u,0]
6 d|..m|-x,0,z|[u,2u,0]
6 d|..m|0,-x,z|[-2u,-u,0]
6 d|..m|x,x,z|[u,-u,0]
1 a|6'm'm|0,0,z|[0,0,0]
`;
