// The crystal systems of space and of the plane, each with its classes, its crystal family and the
// lattice systems on whose lattices its classes act.

import {
  CrystalClass,
  CrystalFamily,
  CrystalSystem,
  LatticeSystem,
  PlaneCrystalFamily,
  PlaneCrystalSystem,
  PlaneLatticeSystem,
  PlanePointGroup,
} from 'symcrys';

for (const system of CrystalSystem.ALL) {
  const classes = CrystalClass.ALL.filter((c) => c.crystalSystem() === system).join(', ');
  const family = CrystalSystem.crystalFamily(system);
  const lattices = CrystalSystem.latticeSystems(system).map(LatticeSystem.format).join(', ');
  console.log(
    `${CrystalSystem.format(system)}: ${classes}; crystal family ${CrystalFamily.format(family)} ` +
      `(${CrystalFamily.symbol(family)}); lattice systems ${lattices}`,
  );
}
for (const plane of PlaneCrystalSystem.ALL) {
  const groups = PlanePointGroup.ALL.filter((g) => g.crystalSystem() === plane).join(', ');
  const family = PlaneCrystalSystem.crystalFamily(plane);
  const lattices = PlaneCrystalSystem.latticeSystems(plane)
    .map(PlaneLatticeSystem.format)
    .join(', ');
  console.log(
    `plane, ${PlaneCrystalSystem.format(plane)}: ${groups}; crystal family ` +
      `${PlaneCrystalFamily.format(family)} (${PlaneCrystalFamily.symbol(family)}); ` +
      `lattice systems ${lattices}`,
  );
}
