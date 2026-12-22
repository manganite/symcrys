// The Patterson symmetry of each plane group and each frieze group: the symmorphic group of its
// lattice whose point group is its Laue class.

import { FriezeGroup, PlaneGroup } from 'symcrys';

const plane = PlaneGroup.ALL.map((g) => `${g} ${g.pattersonSymmetry()}`);
console.log(`plane groups: ${plane.join(', ')}`);
const frieze = FriezeGroup.ALL.map((g) => `${g} ${g.pattersonSymmetry()}`);
console.log(`frieze groups: ${frieze.join(', ')}`);
