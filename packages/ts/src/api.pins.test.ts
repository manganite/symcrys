/**
 * The API pins replayed in TypeScript (testUtils/apiCalls.ts): each pinned call of the public API
 * gives the pinned answer, and every export of the three entry points is pinned at least once, so
 * that the Python test, which replays the same file through the Python layer, reaches every
 * function. Behavioural pins (fixture class (c)): a difference is a change of behaviour that its
 * pull request lists before re-capturing, or a bug.
 */

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { API_PINS_FILE, ENTRY_POINTS, UNPINNED, answer, apiCalls, type ApiPin } from './testUtils/apiCalls.js';
import { normalised } from './testUtils/itcBaseline.js';

interface PinFile {
  readonly revision: string;
  readonly pins: readonly ApiPin[];
}

const pinned = JSON.parse(readFileSync(new URL(`./${API_PINS_FILE}`, import.meta.url), 'utf8')) as PinFile;
// Arguments computed with Math (a cell from its angles) rounded as the answers are, so that a
// change in the last bit of the engine's Math does not change the id of a call.
const id = (p: { entry: string; name: string; args?: readonly unknown[] }): string =>
  `${p.entry} ${p.name}${p.args ? JSON.stringify(normalised(p.args)) : ''}`;

describe(`the API pins (pins of ${pinned.revision})`, () => {
  it('are the calls of testUtils/apiCalls.ts, in the same order, a refused call pinned with its error', () => {
    expect(pinned.pins.map(id)).toEqual(apiCalls().map(id));
    expect(pinned.pins.map((p) => p.error !== undefined)).toEqual(apiCalls().map((c) => c.refused === true));
  });

  it('pin every export of every entry point at least once', () => {
    for (const [entry, module] of Object.entries(ENTRY_POINTS)) {
      const names = new Set(pinned.pins.filter((p) => p.entry === entry).map((p) => p.name));
      const missing = Object.keys(module).filter((k) => !UNPINNED.has(k) && !names.has(k));
      expect(missing, entry).toEqual([]);
    }
  });

  it('pin refusals as well: each pin of an error is a call that throws that error (#285)', () => {
    const refused = pinned.pins.filter((p) => (p as { error?: string }).error !== undefined);
    expect(refused.length).toBeGreaterThan(0);
    const answered: string[] = [];
    for (const p of refused) {
      try {
        answer(p);
        answered.push(id(p));
      } catch (e) {
        expect((e as Error).constructor.name, id(p)).toBe(p.error);
        expect((e as Error).message, id(p)).toBe(p.message);
      }
    }
    expect(answered).toEqual([]);
  });

  it('give the pinned answer to every call', () => {
    const differ: string[] = [];
    for (const p of pinned.pins) {
      if ((p as { error?: string }).error !== undefined) continue;
      const value = answer(p);
      if (JSON.stringify(value) !== JSON.stringify(p.value)) differ.push(id(p));
    }
    expect(differ).toEqual([]);
  });
});
