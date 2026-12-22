// A measured cell that is square only within the error of its edges, 4.000 and 4.002: refused for
// the plane group p4gm within the default tolerance, with its deviation, and taken within a wider
// one.

import { PlaneCellParameters, PlaneGroup, SymcrysError } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
const latticeBasis = new PlaneCellParameters({ a: 4.0, b: 4.002, gamma: 90.0 }).latticeBasis();
const x = [0.1, 0.3];
try {
  p4gm.wyckoffDistances(x, { latticeBasis });
  throw new Error('the cell is not square within the default tolerance');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'MetricNotKept') {
    const operation = p4gm.operations()[error.data.index];
    console.log(`${operation} changes the metric by ${error.data.deviation.toFixed(6)}`);
  } else {
    throw error;
  }
}
for (const distance of p4gm.wyckoffDistances(x, { latticeBasis, tolerance: 2e-3 })) {
  console.log(`position ${distance.position.letter()}: ${distance.distance.toFixed(4)}`);
}
