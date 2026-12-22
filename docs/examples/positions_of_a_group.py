"""The Wyckoff positions of a plane group and of a frieze group, the general position first: the
multiplicity, the letter, the oriented site-symmetry symbol and the coordinates of each."""

from collections.abc import Sequence

from symcrys import WyckoffPosition
from symcrys.frieze_groups import FriezeGroup
from symcrys.plane_groups import PlaneGroup


def show(positions: Sequence[WyckoffPosition]) -> None:
    """Each position: its multiplicity and letter, its site-symmetry symbol and its coordinates."""
    for position in positions:
        coordinates = "; ".join(str(c) for c in position.coordinates())
        print(
            f"  {position.multiplicity()}{position.letter()} "
            f"{position.site_symmetry_symbol()} {coordinates}"
        )


p4gm = PlaneGroup("p4gm").standard_setting()
print(f"{p4gm}:")
show(p4gm.wyckoff_positions())
p2mg = FriezeGroup("p2mg").standard_setting()
print(f"frieze group {p2mg}:")
show(p2mg.wyckoff_positions())
