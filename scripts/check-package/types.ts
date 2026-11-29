// The declarations of the installed package, type-checked as a user's project would
// (scripts/check-package.mjs): the three entry points resolve, and their types are not `any`.
import { pointGroup, VERSION, type PointGroup, type PointGroupKey } from 'symcrys';
import { pointGroup as magneticPointGroup, type PointGroup as MagneticPointGroup } from 'symcrys/magnetic';
import { wyckoffPositions, type WyckoffPosition } from 'symcrys/plane';

const key: PointGroupKey = '4/mmm';
const group: PointGroup = pointGroup(key);
const order: number = group.order;
// @ts-expect-error a field that no type of symcrys has
void group.notAFieldOfPointGroup;

const magnetic: MagneticPointGroup = magneticPointGroup("4/m'm'm'");
const crystalClass: PointGroupKey = magnetic.crystalClass;
// @ts-expect-error the key of a group is a string
const wrong: number = magnetic.key;

const positions: readonly WyckoffPosition[] = wyckoffPositions('p4mm');
const version: string = VERSION;

export { order, crystalClass, wrong, positions, version };
