import { SourceMap } from 'node:module';
import { describe, expect, test } from 'vitest';
import { internalFieldNames } from './field-names.ts';
import { renameInternalFields } from './rename-fields.ts';

const { status, onChange, firstDependent, firstKnownMarkedDependentEdge } =
  internalFieldNames;

/** Renames `code` as a TypeScript file, or as JavaScript for a `.js` name. */
async function rename(code: string, fileName = 'fixture.ts'): Promise<string> {
  return (await renameInternalFields(code, fileName)).code;
}

/** Evaluates `code`, which declares `function run`, and returns `run`. */
function evaluateRun(code: string): (...args: Array<unknown>) => unknown {
  return new Function(`${code}\nreturn run;`)();
}

/** Renames `fixture`, which declares `function run`, and returns `run`. */
async function renamedRun(
  fixture: string,
  fileName?: string,
): Promise<(...args: Array<unknown>) => unknown> {
  return evaluateRun(await rename(fixture, fileName));
}

describe('renameInternalFields renames', () => {
  test('a property access, in TypeScript with types', async () => {
    const run = await renamedRun(
      `interface Node { status: number }
       function run(n: Node): number { return n.status; }`,
    );
    expect(run({ [status]: 1 })).toBe(1);
    expect(run({ status: 1 })).toBeUndefined();
  });

  test('a property access, in JavaScript', async () => {
    const run = await renamedRun(
      'function run(n) { return n.status; }',
      'fixture.js',
    );
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('a key of an object literal', async () => {
    const run = await renamedRun('function run(x) { return { status: x }; }');
    expect(run(1)).toEqual({ [status]: 1 });
  });

  test('a shorthand key', async () => {
    const run = await renamedRun(
      'function run(status: number) { return { status }; }',
    );
    expect(run(1)).toEqual({ [status]: 1 });
  });

  test('a shorthand destructuring', async () => {
    const run = await renamedRun(
      'function run(n) { const { status } = n; return status; }',
    );
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('a destructuring with a new name', async () => {
    const run = await renamedRun(
      'function run(n) { const { status: s } = n; return s; }',
    );
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('a computed access with a single-quoted string', async () => {
    const run = await renamedRun("function run(n) { return n['status']; }");
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('a computed access with a double-quoted string', async () => {
    const run = await renamedRun('function run(n) { return n["status"]; }');
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('a template literal without substitutions', async () => {
    const run = await renamedRun('function run(n) { return n[`status`]; }');
    expect(run({ [status]: 1 })).toBe(1);
  });

  test('the left operand of `in`', async () => {
    const run = await renamedRun("function run(n) { return 'status' in n; }");
    expect(run({ [status]: 1 })).toBe(true);
    expect(run({ status: 1 })).toBe(false);
  });

  test('the key argument of Object.defineProperty', async () => {
    const run = await renamedRun(
      "function run(n) { return Object.defineProperty(n, 'onChange', { value: 1 }); }",
    );
    const defined = run({});
    expect(Object.getOwnPropertyNames(defined)).toEqual([onChange]);
  });
});

describe('renameInternalFields keeps', () => {
  test('`value`', async () => {
    const run = await renamedRun(
      'function run(n) { return { value: n.value }; }',
    );
    expect(run({ value: 1 })).toEqual({ value: 1 });
  });

  test('a property that is not an internal field', async () => {
    const run = await renamedRun(
      "function run(n) { return { other: n.other, quoted: n['quoted'] }; }",
    );
    expect(run({ other: 1, quoted: 2 })).toEqual({ other: 1, quoted: 2 });
  });

  test('a string that contains a field name among other text', async () => {
    const run = await renamedRun(
      `function run() { return ['status ', 'onChange-missed', "a status b", \`status \`]; }`,
    );
    expect(run()).toEqual([
      'status ',
      'onChange-missed',
      'a status b',
      'status ',
    ]);
  });

  test('a field name in a comment', async () => {
    const code = await rename(
      '/*! status, onChange */\nfunction run() { return 1; }',
    );
    expect(code).toContain('/*! status, onChange */');
  });

  test('a local variable and a function named after fields', async () => {
    const fixture = `function run() {
       const status = 1;
       function onChange() {}
       return [status, onChange.name];
     }`;
    const code = await rename(fixture);
    expect(code).toContain('const status = 1');
    expect(evaluateRun(code)()).toEqual([1, 'onChange']);
  });

  test('a template literal with a substitution', async () => {
    const run = await renamedRun(
      'function run(x) { return [`${x}status`, `status${x}`]; }',
    );
    expect(run('-')).toEqual(['-status', 'status-']);
  });
});

describe('renameInternalFields preserves', () => {
  test('the result of a program that uses the long names', async () => {
    const fixture = `function run() {
      const node = { status: 1, firstDependent: null, value: 'v' };
      let reads = 0;
      let current = node.status;
      Object.defineProperty(node, 'status', {
        get: () => { reads += 1; return current; },
        set: (next) => { current = next; },
      });
      node['status'] = node.status + 1;
      const { status, firstDependent: dependent } = node;
      const edge = { firstDependent: node, onChange: () => 'changed' };
      return {
        destructured: status,
        renamedBinding: dependent,
        value: node.value,
        hasOnChange: 'onChange' in edge,
        hasMissing: 'status ' in edge,
        changed: edge.onChange(),
        chained: edge[\`firstDependent\`].status,
        keys: Object.keys(edge).length,
        reads,
      };
    }`;
    const original = evaluateRun(fixture)();
    const renamed = (await renamedRun(fixture, 'fixture.js'))();
    expect(renamed).toEqual(original);
    expect(original).toEqual({
      destructured: 2,
      renamedBinding: null,
      value: 'v',
      hasOnChange: true,
      hasMissing: false,
      changed: 'changed',
      chained: 2,
      keys: 2,
      reads: 3,
    });
  });

  test('the result of a program with no internal fields', async () => {
    const fixture = `function run() {
      const point = { x: 1, y: 2, value: 3 };
      const { x, ...rest } = point;
      return [x, rest, 'x' in point, \`\${point.y}\`];
    }`;
    const renamed = (await renamedRun(fixture, 'fixture.js'))();
    expect(renamed).toEqual(evaluateRun(fixture)());
  });

  test('the original position of a token after a renamed string', async () => {
    const fixture = `const n = {};
Object.defineProperty(n, 'firstKnownMarkedDependentEdge', { value: 1 }); const later = n.firstDependent;`;
    const result = await renameInternalFields(fixture, 'fixture.ts');
    expect(result.code).toContain(`"${firstKnownMarkedDependentEdge}"`);
    expect(result.code).toContain(`n.${firstDependent}`);

    const originalLine = 1;
    const originalColumn = fixture.split('\n')[originalLine]!.indexOf('later');
    const generatedLines = result.code.split('\n');
    const generatedLine = generatedLines.findIndex((line) =>
      line.includes('later'),
    );
    const generatedColumn = generatedLines[generatedLine]!.indexOf('later');

    const entry = new SourceMap(JSON.parse(result.map)).findEntry(
      generatedLine,
      generatedColumn,
    );
    expect(entry).toMatchObject({
      generatedLine,
      generatedColumn,
      originalSource: 'fixture.ts',
      originalLine,
      originalColumn,
    });
  });
});

describe('renameInternalFields on degenerate input', () => {
  test('returns empty code for empty input', async () => {
    expect(await rename('')).toBe('');
    expect(await rename('', 'fixture.js')).toBe('');
  });
});
