"""Draws the figures of the README into `docs/readme/`, each computed by the Python package.

Run with the package and NumPy installed: ``python docs/scripts/readme_figures.py``. The figures are
SVG without text, so that they need no font; what they show stands below them in the README.
"""

from __future__ import annotations

from collections.abc import Iterable, Sequence
from pathlib import Path

import numpy as np
import numpy.typing as npt

from symcrys import TensorProperty
from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup
from symcrys.plane_groups import PlaneGroup

Array = npt.NDArray[np.float64]

OUT = Path(__file__).parent.parent / "readme"
SIZE = 320
NAVY, BLUE, LIGHT, ORANGE, GREY = "#12304d", "#2f7ed0", "#8cc4ff", "#d9632b", "#9fb0c0"


def _points(points: Array | Sequence[Array]) -> str:
    return " ".join(f"{x:.2f},{y:.2f}" for x, y in points)


def _line(p: Array, q: Array, colour: str, width: float, dash: str = "") -> str:
    dashed = f' stroke-dasharray="{dash}"' if dash else ""
    return (
        f'<path d="M{p[0]:.2f} {p[1]:.2f}L{q[0]:.2f} {q[1]:.2f}" stroke="{colour}" '
        f'stroke-width="{width}" stroke-linecap="round"{dashed}/>'
    )


def _circle(p: Array, r: float, fill: str, stroke: str = "none", width: float = 0) -> str:
    return (
        f'<circle cx="{p[0]:.2f}" cy="{p[1]:.2f}" r="{r}" fill="{fill}" stroke="{stroke}" '
        f'stroke-width="{width}"/>'
    )


def _axis(p: Array, n: int, r: float, turn: float = 0.0, fill: str = NAVY) -> str:
    """The printed symbol of an n-fold rotation point: a lens for 2, else a regular polygon."""
    if n == 2:
        c, s = np.cos(turn), np.sin(turn)
        a, b = p + r * np.array([c, s]), p - r * np.array([c, s])
        return (
            f'<path d="M{a[0]:.2f} {a[1]:.2f}A{1.25 * r:.2f} {1.25 * r:.2f} 0 0 1 {b[0]:.2f} '
            f'{b[1]:.2f}A{1.25 * r:.2f} {1.25 * r:.2f} 0 0 1 {a[0]:.2f} {a[1]:.2f}Z" fill="{fill}"/>'
        )
    angles = turn + 2 * np.pi * np.arange(n) / n
    corners = p + r * np.stack([np.cos(angles), np.sin(angles)], axis=1)
    return f'<polygon points="{_points(corners)}" fill="{fill}"/>'


def _write(name: str, title: str, parts: Iterable[str]) -> None:
    text = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" '
        f'viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="{title}"><title>{title}</title>'
        f'<rect x="0.5" y="0.5" width="{SIZE - 1}" height="{SIZE - 1}" rx="12" fill="#ffffff" '
        f'stroke="#d5dee7"/><g fill="none">' + "".join(parts) + "</g></svg>\n"
    )
    OUT.mkdir(exist_ok=True)
    (OUT / f"{name}.svg").write_text(text, encoding="utf-8")


def _clip(point: Array, direction: Array) -> tuple[Array, Array]:
    """The part of a line inside the cell from 0,0 to 1,1."""
    low, high = -np.inf, np.inf
    for x, d in zip(point, direction, strict=True):
        if d:
            ends = sorted((-x / d, (1 - x) / d))
            low, high = max(low, ends[0]), min(high, ends[1])
    return point + low * direction, point + high * direction


def plane_group() -> None:
    """The symmetry elements of p4gm in the cell, and the images of a flag in general position."""
    setting = PlaneGroup("p4gm").standard_setting()

    def place(x: Array) -> Array:
        return np.array([50 + 220 * x[1], 50 + 220 * x[0]])

    parts = [f'<rect x="50" y="50" width="220" height="220" stroke="{GREY}"/>']
    points = []
    for element in setting.symmetry_elements_in([0, 0], [1, 1]):
        location = element.location
        origin = np.array(location.constant, dtype=float)
        if element.dimension() == 0:
            points.append((element.n, origin))
            continue
        linear = np.array(location.linear, dtype=float)
        start, end = _clip(origin, linear[:, np.abs(linear).sum(axis=0).argmax()])
        if np.allclose(start, end):
            continue
        glide = element.intrinsic_translation is not None
        parts.append(
            _line(place(start), place(end), BLUE if glide else NAVY, 1.6 if glide else 2.6,
                  "7 5" if glide else "")
        )
    # The flag: its foot, the end of its mast and the tip of the cloth.
    flag = np.array([[0.07, 0.10], [0.25, 0.10], [0.205, 0.18], [0.16, 0.10]])
    for op in setting.operations():
        w = np.array(op.linear_part(), dtype=float)
        images = flag @ w.T + np.array(op.translation_part(), dtype=float)
        images -= np.floor(images.mean(axis=0))
        colour = ORANGE if np.linalg.det(w) < 0 else BLUE
        foot, top, tip, low = (place(x) for x in images)
        parts += [
            _line(foot, top, colour, 3),
            f'<polygon points="{_points([top, tip, low])}" fill="{colour}"/>',
            _circle(foot, 4, colour),
        ]
    parts += [_axis(place(x), n, 10 if n == 4 else 8.5, 0.0 if n == 4 else np.pi / 2)
              for n, x in points]
    _write("plane-group", "Symmetry elements of the plane group p4gm and a flag with its images", parts)


def wyckoff_positions() -> None:
    """One point of each Wyckoff position of p6mm with its images in the cell."""
    setting = PlaneGroup("p6mm").standard_setting()
    # As ITA draws it: the origin at the upper left, a down and to the left, b to the right.
    a, b = np.array([-0.5, np.sqrt(3) / 2]), np.array([1.0, 0.0])

    def place(x: Array) -> Array:
        p = x[0] * a + x[1] * b
        return np.array([116 + 176 * p[0], 84 + 176 * p[1]])

    corners = [place(np.array(x, dtype=float)) for x in ((0, 0), (1, 0), (1, 1), (0, 1))]
    parts = [f'<polygon points="{_points(corners)}" fill="#f3f8fd" stroke="{GREY}"/>']
    looks = {"f": (GREY, 4.0), "e": ("#3aa17e", 5.0), "d": (ORANGE, 5.0), "c": (BLUE, 7.0),
             "b": ("#8a5cc2", 8.0), "a": (NAVY, 10.0)}
    at = {"f": np.array([0.45, 0.14]), "e": np.array([0.19, 0.0]), "d": np.array([0.29, 0.0])}
    for position in setting.wyckoff_positions():
        colour, r = looks[position.letter()]
        x = at.get(position.letter(), np.zeros(2))
        for coordinates in position.coordinates():
            image = np.array(coordinates.linear, dtype=float) @ x
            image = (image + np.array(coordinates.constant, dtype=float)) % 1.0
            # A point on the border of the cell is drawn on each side that it lies on.
            for i in ((0, 1) if np.isclose(image[0], 0) else (0,)):
                for j in ((0, 1) if np.isclose(image[1], 0) else (0,)):
                    parts.append(_circle(place(image + [i, j]), r, colour))
    _write("wyckoff-positions", "The Wyckoff positions of the plane group p6mm in the cell", parts)


def _polyhedron(normals: Array) -> list[Array]:
    """The faces of the convex body bounded by the planes n·x = 1, each by its corners in order."""
    corners: list[Array] = []
    count = len(normals)
    for i in range(count):
        for j in range(i):
            for k in range(j):
                m = normals[[i, j, k]]
                if abs(np.linalg.det(m)) < 1e-9:
                    continue
                x = np.linalg.solve(m, np.ones(3))
                if (normals @ x < 1 + 1e-9).all() and not any(np.allclose(x, c) for c in corners):
                    corners.append(x)
    faces = []
    for n in normals:
        on = np.array([c for c in corners if np.isclose(n @ c, 1)])
        centre = on.mean(axis=0)
        u = on[0] - centre
        v = np.cross(n, u)
        order = np.argsort(np.arctan2((on - centre) @ v / np.linalg.norm(v),
                                      (on - centre) @ u / np.linalg.norm(u)))
        faces.append(on[order])
    return faces


def crystal_form() -> None:
    """The form {321} of m-3m: the images of the face (321), shaded by their inclination."""
    setting = CrystalClass("m-3m").standard_setting()
    # The basis of a cubic setting is orthonormal: the indices of a face are those of its normal.
    general = np.array([3.0, 2.0, 1.0])
    normals = np.array([op.matrix() @ general for op in setting.cartesian_operations()])
    normals /= np.linalg.norm(general)
    turn, tilt = np.radians(-28.0), np.radians(22.0)
    right = np.array([np.cos(turn), np.sin(turn), 0.0])
    towards = np.array([-np.sin(turn) * -np.cos(tilt), np.cos(turn) * -np.cos(tilt), np.sin(tilt)])
    up = np.cross(towards, right)
    light = 0.55 * towards + 0.65 * up - 0.5 * right
    light /= np.linalg.norm(light)
    dark, bright = np.array([0x1D, 0x4F, 0x80]), np.array([0xD6, 0xEA, 0xFF])
    parts = []
    for normal, face in zip(normals, _polyhedron(normals), strict=True):
        if normal @ towards <= 1e-9:
            continue
        shade = np.clip(0.5 + 0.5 * float(normal @ light), 0, 1) ** 1.6
        red, green, blue = (dark + shade * (bright - dark)).astype(int)
        drawn = [160 + 118 * np.array([x @ right, -(x @ up)]) for x in face]
        parts.append(f'<polygon points="{_points(drawn)}" fill="#{red:02x}{green:02x}{blue:02x}" '
                     f'stroke="{NAVY}" stroke-width="1.3" stroke-linejoin="round"/>')
    _write("crystal-form", "The crystal form {321} of the class m-3m, a hexaoctahedron", parts)


def stereogram() -> None:
    """The symmetry elements of 4/mmm in stereographic projection, and the poles of an orbit."""
    setting = CrystalClass("4/mmm").standard_setting()
    centre, radius = np.array([160.0, 160.0]), 122.0

    def place(x: Array) -> Array:
        x = x / np.linalg.norm(x)
        p = x[:2] / (1 + abs(x[2]))
        return np.array([centre[0] + radius * p[1], centre[1] + radius * p[0]])

    frame = np.array(setting.lattice_basis().basis(), dtype=float)
    parts = [_circle(centre, radius, "none", NAVY, 3)]
    axes = []
    for element in setting.symmetry_elements():
        if element.axis is None:
            continue
        axis = frame @ np.array(element.axis.indices, dtype=float)
        if element.kind.name == "Mirror" and abs(axis[2]) < 1e-9:
            along = np.array([-axis[1], axis[0], 0.0])
            parts.append(_line(place(along), place(-along), NAVY, 2.4))
        elif element.kind.name == "Rotation":
            axes.append((element.n, axis))
    for n, axis in axes:
        if n == 4:
            # The square of 4/m has the open circle of the inversion centre.
            parts += [_axis(place(axis), 4, 13, 0.0), _circle(place(axis), 3.4, "#ffffff")]
        elif abs(axis[2]) < 1e-9:
            for end in (axis, -axis):
                p = place(end)
                # The lens lies along the circle.
                turn = float(np.arctan2(*(p - centre)[::-1])) + np.pi / 2
                parts.append(_axis(p, 2, 10, turn))
    for entry in setting.orbit(np.array([0.62, 0.62 * np.tan(np.pi / 8), 0.62])):
        x = frame @ np.array(entry.image, dtype=float)
        parts.append(_circle(place(x), 5, ORANGE) if x[2] > 0
                     else _circle(place(x), 9, "none", BLUE, 2.2))
    _write("stereogram", "Stereogram of the class 4/mmm with the poles of a general direction", parts)


def magnetic_group() -> None:
    """A moment in general position under 4/mm'm', seen along the fourfold axis."""
    setting = MagneticPointGroup("4/mm'm'").standard_setting()
    # Halfway between two of the mirror planes, with the moment pointing away from the axis.
    outwards = np.array([np.cos(np.pi / 8), np.sin(np.pi / 8), 0.0])
    position, moment = outwards + np.array([0.0, 0.0, 0.3]), 0.42 * outwards
    parts = [
        _line(np.array([160 - 130 * c, 160 - 130 * s]), np.array([160 + 130 * c, 160 + 130 * s]),
              LIGHT, 2, "7 5")
        for c, s in ((np.cos(t), np.sin(t)) for t in np.pi / 4 * np.arange(4))
    ]
    for op in setting.cartesian_operations():
        r = np.array(op.matrix(), dtype=float)
        x = r @ position
        if x[2] < 0:
            continue
        # A moment is an axial vector, which time reversal reverses.
        m = np.linalg.det(r) * (-1 if op.has_time_reversal() else 1) * (r @ moment)
        colour = ORANGE if op.has_time_reversal() else BLUE
        at, along = np.array([x[1], x[0]]), np.array([m[1], m[0]])
        unit = along / np.linalg.norm(along)
        side = np.array([-unit[1], unit[0]])
        tail, tip = 160 + 105 * (at - along / 2), 160 + 105 * (at + along / 2)
        parts += [
            _line(tail, tip - 8 * unit, colour, 4),
            f'<polygon points="{_points([tip + 4 * unit, tip - 10 * unit + 7 * side, tip - 10 * unit - 7 * side])}" fill="{colour}"/>',
        ]
    centre = np.array([160.0, 160.0])
    parts += [_axis(centre, 4, 13, 0.0), _circle(centre, 3.4, "#ffffff")]
    _write("magnetic-group", "A magnetic moment and its images under the group 4/mm'm'", parts)


def tensor() -> None:
    """The longitudinal piezoelectric effect of the class 32 in the plane normal to its axis."""
    form = CrystalClass("32").standard_setting().tensor_form(TensorProperty.Piezoelectric.spec())
    # The first independent component, d_xxx, with the components that follow from it.
    d = np.array(form.basis()[0], dtype=float).reshape(3, 3, 3)
    angles = np.linspace(0, 2 * np.pi, 721)
    n = np.stack([np.cos(angles), np.sin(angles), np.zeros_like(angles)], axis=1)
    effect = np.einsum("ijk,ai,aj,ak->a", d, n, n, n)
    centre = np.array([160.0, 160.0])
    parts = [_circle(centre, r, "none", "#dfe7ef", 1.2) for r in (40, 80, 120)]
    parts += [_line(centre - 132 * v, centre + 132 * v, "#dfe7ef", 1.2)
              for v in (np.array([1.0, 0.0]), np.array([0.0, 1.0]))]
    for sign, colour in ((1, BLUE), (-1, ORANGE)):
        r = 120 * np.clip(sign * effect, 0, None)
        curve = centre + r[:, None] * n[:, :2] * [1, -1]
        parts.append(f'<polygon points="{_points(curve)}" fill="{colour}" fill-opacity="0.22" '
                     f'stroke="{colour}" stroke-width="2.6" stroke-linejoin="round"/>')
    parts.append(_axis(centre, 3, 11, -np.pi / 2))
    _write("tensor", "Longitudinal piezoelectric effect of the class 32 around its threefold axis", parts)


if __name__ == "__main__":
    plane_group()
    wyckoff_positions()
    crystal_form()
    stereogram()
    magnetic_group()
    tensor()
