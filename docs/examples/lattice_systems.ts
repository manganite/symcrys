// The lattice systems of space and of the plane, each with its Bravais lattices and its holohedry,
// and which Bravais lattices are centred.

import { BravaisLattice, LatticeSystem, PlaneBravaisLattice, PlaneLatticeSystem } from 'symcrys';

for (const system of LatticeSystem.ALL) {
  const lattices = LatticeSystem.bravaisLattices(system)
    .map((l) => `${BravaisLattice.format(l)}${BravaisLattice.isCentred(l) ? ' (centred)' : ''}`)
    .join(', ');
  const holohedry = LatticeSystem.holohedry(system);
  console.log(`${LatticeSystem.format(system)}: ${lattices}; holohedry ${holohedry}`);
}
for (const plane of PlaneLatticeSystem.ALL) {
  const lattices = PlaneLatticeSystem.bravaisLattices(plane)
    .map((l) => {
      const centred = PlaneBravaisLattice.isCentred(l) ? ' (centred)' : '';
      return `${PlaneBravaisLattice.format(l)}${centred}`;
    })
    .join(', ');
  const holohedry = PlaneLatticeSystem.holohedry(plane);
  console.log(`plane, ${PlaneLatticeSystem.format(plane)}: ${lattices}; holohedry ${holohedry}`);
}
