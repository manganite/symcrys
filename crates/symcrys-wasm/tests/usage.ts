// The declarations of the package as a caller imports them, checked by `tsc` under `strict`.

import { version } from 'symcrys';

export const packageVersion: string = version();
