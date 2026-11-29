// The checks of the installed npm package, the same in Node (node.mjs, require.cjs) and in the
// browser (browser.js): each entry point reports the version of the installed package.json, and
// its numbers of groups and the answer to one call are those printed. Run by scripts/check-package.mjs in an empty
// project, where 'symcrys' is the installed tarball.

/**
 * What fails for the three entry points of the installed package; empty if nothing does.
 * @param {any} classes the module `symcrys`
 * @param {any} magnetic the module `symcrys/magnetic`
 * @param {any} plane the module `symcrys/plane`
 * @param {string} version the version of the installed `symcrys/package.json`
 * @returns {string[]}
 */
export function check(classes, magnetic, plane, version) {
  /** @type {string[]} */
  const failures = [];
  /** @param {string} what @param {unknown} actual @param {unknown} expected */
  const expect = (what, actual, expected) => {
    if (actual !== expected) failures.push(`${what}: ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`);
  };
  /** @param {string} what @param {() => unknown} actual @param {unknown} expected */
  const expectCall = (what, actual, expected) => {
    try {
      expect(what, actual(), expected);
    } catch (error) {
      failures.push(`${what}: ${error instanceof Error ? `${error.name}: ${error.message}` : String(error)}`);
    }
  };

  expect('symcrys VERSION', classes.VERSION, version);
  expect('symcrys/magnetic VERSION', magnetic.VERSION, version);
  expect('symcrys/plane VERSION', plane.VERSION, version);

  // The general form of 4/mmm, the ditetragonal dipyramid, has 16 faces (ITA, 6th ed. (2016),
  // Table 3.2.1.3, p. 724): the order of the group.
  expect('symcrys POINT_GROUP_KEYS.length', classes.POINT_GROUP_KEYS?.length, 32);
  expectCall("symcrys pointGroup('4/mmm').order", () => classes.pointGroup('4/mmm').order, 16);

  // The 122 magnetic point groups, 58 of them black-and-white (ITC Vol. D, 2nd ed. (2013),
  // Table 1.2.6.12, p. 66). 4/m'm'm' is a group of the family of 4/mmm, with the same order.
  expect('symcrys/magnetic POINT_GROUP_KEYS.length', magnetic.POINT_GROUP_KEYS?.length, 122);
  expect('symcrys/magnetic BLACK_WHITE_POINT_GROUP_KEYS.length', magnetic.BLACK_WHITE_POINT_GROUP_KEYS?.length, 58);
  expectCall(
    "symcrys/magnetic pointGroup(\"4/m'm'm'\")",
    () => {
      const group = magnetic.pointGroup("4/m'm'm'");
      return `${group.crystalClass} ${group.order}`;
    },
    '4/mmm 16',
  );

  // p4mm, plane group 11: the positions 8g, 4f, 4e, 4d, 2c, 1b, 1a (ITA, 6th ed. (2016), p. 186).
  expect('symcrys/plane PLANE_GROUP_KEYS.length', plane.PLANE_GROUP_KEYS?.length, 17);
  expectCall(
    "symcrys/plane wyckoffPositions('p4mm')",
    () =>
      plane
        .wyckoffPositions('p4mm')
        .map((/** @type {{ multiplicity: number, letter: string }} */ w) => `${w.multiplicity}${w.letter}`)
        .join(' '),
    '8g 4f 4e 4d 2c 1b 1a',
  );

  return failures;
}
