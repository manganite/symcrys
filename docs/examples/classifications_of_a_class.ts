// The four classifications for the class -3m: its crystal system and crystal family, the lattice
// systems on whose lattices it acts with their holohedries, and the axes of each of its settings.

import {
  AxialSystem,
  BravaisLattice,
  CrystalClass,
  CrystalFamily,
  CrystalSystem,
  LatticeSystem,
} from 'symcrys';

const d3d = CrystalClass.of('-3m');
const system = d3d.crystalSystem();
const family = CrystalSystem.crystalFamily(system);
console.log(
  `-3m: crystal system ${CrystalSystem.format(system)}, crystal family ${CrystalFamily.format(family)}`,
);
for (const lattice of d3d.latticeSystems()) {
  const lattices = LatticeSystem.bravaisLattices(lattice).map(BravaisLattice.format).join(', ');
  const holohedry = LatticeSystem.holohedry(lattice);
  console.log(
    `  lattice system ${LatticeSystem.format(lattice)}: ${lattices}, holohedry ${holohedry}`,
  );
}
for (const setting of d3d.settings()) {
  const axes = setting.axes();
  if (axes === undefined) throw new Error('a setting of -3m has axes');
  console.log(
    `  setting ${setting.number()}, ${setting.fullSymbol()}: ${AxialSystem.format(axes)}`,
  );
}
