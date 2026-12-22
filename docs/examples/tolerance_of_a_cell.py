"""A measured cell that is square only within the error of its edges, 4.000 and 4.002: refused for
the plane group p4gm within the default tolerance, with its deviation, and taken within a wider
one."""

from symcrys import MetricNotKeptError
from symcrys.lattices import PlaneCellParameters
from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
basis = PlaneCellParameters(4.0, 4.002, 90.0).lattice_basis()
x = [0.1, 0.3]
try:
    p4gm.wyckoff_distances(x, lattice_basis=basis)
except MetricNotKeptError as error:
    operation = p4gm.operations()[error.index]
    print(f"{operation} changes the metric by {error.deviation:.6f}")
else:
    raise AssertionError("the cell is not square within the default tolerance")
for distance in p4gm.wyckoff_distances(x, lattice_basis=basis, tolerance=2e-3):
    print(f"position {distance.position.letter()}: {distance.distance:.4f}")
