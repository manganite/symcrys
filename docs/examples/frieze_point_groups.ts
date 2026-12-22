// The point groups of the frieze groups: each a setting of a plane point group, the one whose
// operations are the linear parts of the frieze group.

import { FriezeGroup } from 'symcrys';

for (const group of FriezeGroup.ALL) {
  const pointGroup = group.standardSetting().pointGroup();
  console.log(
    `${group}: ${pointGroup.key()}, setting ${pointGroup.number()} (${pointGroup}): ` +
      `${pointGroup.operations().join(' ')}`,
  );
}
