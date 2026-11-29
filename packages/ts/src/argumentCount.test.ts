/**
 * Every exported function refuses a surplus argument with a RangeError that names it, so that a
 * caller of plain JavaScript (or of the bundle that Python runs) does not get an answer to a call it
 * did not mean, `symbol('32', {}, 'birss')` answered in ITC. The largest number of arguments of each
 * export is read from its declared signatures (all overloads; a rest parameter takes any number), by
 * the TypeScript compiler, so that a new export cannot be left out; the call is one of the API pins
 * (`testUtils/apiCalls.ts`), padded with `undefined` to that number, and one argument more.
 */

import { fileURLToPath } from 'node:url';
import ts from 'typescript';
import { describe, expect, it } from 'vitest';
import { apiCalls, ENTRY_POINTS, type EntryPoint } from './testUtils/apiCalls.js';

const FILES: Record<EntryPoint, string> = {
  symcrys: 'index.ts',
  'symcrys/magnetic': 'magnetic.ts',
  'symcrys/plane': 'plane.ts',
};

/** The largest number of arguments of every exported function of each entry point, from its signatures. */
function declaredCounts(): Record<EntryPoint, Map<string, number>> {
  const files = Object.values(FILES).map((f) => fileURLToPath(new URL(f, import.meta.url)));
  const program = ts.createProgram(files, {
    strict: true,
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
    target: ts.ScriptTarget.ES2022,
    noEmit: true,
  });
  const checker = program.getTypeChecker();
  const out = {} as Record<EntryPoint, Map<string, number>>;
  for (const [entry, file] of Object.entries(FILES) as [EntryPoint, string][]) {
    const source = program.getSourceFile(fileURLToPath(new URL(file, import.meta.url)))!;
    const counts = new Map<string, number>();
    for (const symbol of checker.getExportsOfModule(checker.getSymbolAtLocation(source)!)) {
      const resolved = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
      const declaration = resolved.valueDeclaration ?? resolved.declarations?.[0];
      if (!declaration) continue;
      const signatures = checker.getTypeOfSymbolAtLocation(resolved, declaration).getCallSignatures();
      if (!signatures.length) continue;
      const most = Math.max(
        ...signatures.map((s) =>
          s.getDeclaration()?.parameters.some((p) => p.dotDotDotToken) ? Infinity : s.parameters.length,
        ),
      );
      counts.set(symbol.getName(), most);
    }
    out[entry] = counts;
  }
  return out;
}

describe('every export refuses a surplus argument (#281)', () => {
  const counts = declaredCounts();
  const calls = apiCalls();

  it('every function of every entry point is declared, and has a call among the API pins', () => {
    for (const [entry, module] of Object.entries(ENTRY_POINTS) as [EntryPoint, Record<string, unknown>][]) {
      for (const [name, value] of Object.entries(module)) {
        if (typeof value !== 'function') continue;
        expect(counts[entry].has(name), `${entry} ${name} has a declared signature`).toBe(true);
        expect(
          calls.some((c) => c.entry === entry && c.name === name && c.args && !(c as { refused?: boolean }).refused),
          `${entry} ${name} has a call`,
        ).toBe(true);
      }
    }
  });

  for (const entry of Object.keys(ENTRY_POINTS) as EntryPoint[]) {
    it(`${entry}: one argument more than the signatures declare is a RangeError naming the function (#281)`, () => {
      const missing: string[] = [];
      for (const [name, value] of Object.entries(ENTRY_POINTS[entry])) {
        if (typeof value !== 'function') continue;
        const most = counts[entry].get(name)!;
        if (!Number.isFinite(most)) continue;
        const call = calls.find(
          (c) => c.entry === entry && c.name === name && c.args && !(c as { refused?: boolean }).refused,
        )!;
        const args = [...call.args!, ...Array(Math.max(0, most - call.args!.length)).fill(undefined), 'surplus'];
        try {
          (value as (...a: unknown[]) => unknown)(...args);
          missing.push(name);
        } catch (e) {
          if (
            !(e instanceof RangeError) ||
            !e.message.includes(name) ||
            !/takes (no arguments|one argument|at most \d+ arguments), not \d+/.test(e.message)
          )
            missing.push(`${name} (${String(e)})`);
        }
      }
      expect(missing, `${entry}: answered or refused otherwise`).toEqual([]);
    });
  }

  it('a call with every declared argument still answers', () => {
    for (const entry of Object.keys(ENTRY_POINTS) as EntryPoint[]) {
      for (const [name, value] of Object.entries(ENTRY_POINTS[entry])) {
        if (typeof value !== 'function') continue;
        const most = counts[entry].get(name)!;
        const call = calls.find(
          (c) => c.entry === entry && c.name === name && c.args && !(c as { refused?: boolean }).refused,
        )!;
        const args = Number.isFinite(most)
          ? [...call.args!, ...Array(Math.max(0, most - call.args!.length)).fill(undefined)]
          : call.args!;
        expect(() => (value as (...a: unknown[]) => unknown)(...args), `${entry} ${name}`).not.toThrow();
      }
    }
  });
});
