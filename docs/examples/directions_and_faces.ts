// Lattice directions and faces read from their text and written in three and in four indices
// (hexagonal axes), carried by an operation, and the zone axis of two faces.

import { CrystalClass, Hkil, Hkl, Uvw } from 'symcrys';

const a = Uvw.parse('[100]', 3);
console.log(`${a} = ${a.toUvtw()}`);
const prism = Hkl.parse('(100)', 3);
console.log(`${prism} = ${prism.toHkil()}`);
const rhombohedron = Hkil.parse('(10-11)');
console.log(`${rhombohedron} = ${rhombohedron.toHkl()}`);

const setting = CrystalClass.of('32').standardSetting();
const op = setting.operations()[1];
const [image, face] = [op.direction(a), op.face(prism)];
console.log(`${op} maps ${a} onto ${image} and ${prism} onto ${face} = ${face.toHkil()}`);

const other = new Hkl(0, 1, 0);
const axis = prism.zoneAxis(other);
if (axis === undefined) throw new Error('two faces that are not parallel have a zone axis');
console.log(`zone axis of ${prism} and ${other}: ${axis}`);
