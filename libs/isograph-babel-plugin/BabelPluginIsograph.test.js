import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { transform } from '@babel/core';
import { afterAll, describe, expect, test } from 'vitest';
import plugin from './BabelPluginIsograph';

/** @type {string[]} */
const projectDirectories = [];

afterAll(() => {
  projectDirectories.forEach((directory) =>
    fs.rmSync(directory, { recursive: true, force: true }),
  );
});

/**
 * Writes `config` as `isograph.config.json` into a new temp directory.
 * @param {Record<string, unknown>} config
 * @returns {string} the directory
 */
function projectWithConfig(config) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'isograph-babel-'));
  projectDirectories.push(directory);
  fs.writeFileSync(
    path.join(directory, 'isograph.config.json'),
    JSON.stringify(config),
  );
  return directory;
}

/**
 * @param {string} code
 * @param {string} projectDirectory
 * @param {string} relativeFilename
 * @param {'module' | 'script'} sourceType
 */
function transformIn(
  code,
  projectDirectory,
  relativeFilename = 'src/components/Home/Header/File.ts',
  sourceType = 'module',
) {
  return (
    transform(code, {
      babelrc: false,
      configFile: false,
      sourceType,
      filename: path.join(projectDirectory, relativeFilename),
      parserOpts: { plugins: ['typescript'] },
      plugins: [[plugin, { searchFrom: projectDirectory }]],
    })?.code ?? ''
  );
}

describe('Babel plugin Isograph', () => {
  const project = projectWithConfig({ source_files: ['src/**'] });

  test('entrypoint imports do not use another plugin’s scope data', () => {
    /** @type {import('@babel/core').PluginObj} */
    const other = {
      visitor: {
        Program(path) {
          path.scope.setData('imports', 'occupied');
        },
      },
    };
    const result = transform('iso(`entrypoint Query.HomeRoute`);', {
      babelrc: false,
      filename: 'Home.ts',
      plugins: [other, [plugin, { searchFrom: project }]],
    });
    expect(result?.code).toContain('HomeRoute/entrypoint.ts');
  });

  test('an entrypoint import needs a source filename', () => {
    expect(() =>
      transform('iso(`entrypoint Query.HomeRoute`);', {
        babelrc: false,
        plugins: [[plugin, { searchFrom: project }]],
      }),
    ).toThrow('needs a filename to import an entrypoint');
  });

  test('should return an identity for non called iso function', () => {
    const code = `
      export const HomeRoute = iso(\`
          field Query.HomeRoute @component {
            pets {
              id
            }
          }
        \`);
      `;

    expect(transformIn(code, project)).toBe('export const HomeRoute = x => x;');
  });

  test('should preserve function call when iso applied', () => {
    const code = `
      import { iso } from '@iso';
      export const HomeRoute = iso(\`
          field Query.HomeRoute @component {
            pets {
              id
            }
          }
        \`)(function HomeRouteComponent(iso) {
        return iso('Render');
      });
      `;

    expect(transformIn(code, project)).toBe(
      [
        "import { iso } from '@iso';",
        'export const HomeRoute = function HomeRouteComponent(iso) {',
        "  return iso('Render');",
        '};',
      ].join('\n'),
    );
  });

  test('should reject a pointer literal', () => {
    const code = 'export const p = iso(`pointer Query.p to Pet { id }`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  });

  test('should transform an entrypoint in a module to an import', () => {
    const code = `function test() { const a=iso(\`entrypoint Query.HomeRoute\`); }`;

    expect(transformIn(code, project)).toBe(
      [
        'import _HomeRoute from "../../../../__isograph/Query/entrypoints/HomeRoute/entrypoint.ts";',
        'function test() {',
        '  const a = _HomeRoute;',
        '}',
      ].join('\n'),
    );
  });

  test('a generic entrypoint imports the record arguments before the field arguments', () => {
    const code =
      'const pair = iso(`entrypoint Array<Option<Number>>.pair<String>`);';

    expect(transformIn(code, project)).toContain(
      '/Array/entrypoints/pair$Option$Number$String/entrypoint.ts',
    );
  });

  test('should import an entrypoint once when it appears twice', () => {
    const code =
      'const a = iso(`entrypoint Query.HomeRoute`); const b = iso(`entrypoint Query.HomeRoute`);';

    expect(transformIn(code, project)).toBe(
      [
        'import _HomeRoute from "../../../../__isograph/Query/entrypoints/HomeRoute/entrypoint.ts";',
        'const a = _HomeRoute;',
        'const b = _HomeRoute;',
      ].join('\n'),
    );
  });

  test('should transform an entrypoint in a script to a require call', () => {
    const code = 'const a = iso(`entrypoint Query.HomeRoute`);';

    expect(
      transformIn(
        code,
        project,
        'src/components/Home/Header/File.ts',
        'script',
      ),
    ).toBe(
      'const a = require("../../../../__isograph/Query/entrypoints/HomeRoute/entrypoint.ts").default;',
    );
  });

  test('should resolve the artifact under output_directory', () => {
    const outputProject = projectWithConfig({
      source_files: ['src/**'],
      output_directory: 'src/generated',
    });
    const code = 'const a = iso(`entrypoint Query.HomeRoute`);';

    expect(transformIn(code, outputProject, 'src/pages/Home.ts')).toBe(
      [
        'import _HomeRoute from "../generated/__isograph/Query/entrypoints/HomeRoute/entrypoint.ts";',
        'const a = _HomeRoute;',
      ].join('\n'),
    );
  });

  test('should prefix ./ when the artifact is in the same folder', () => {
    const code = 'const a = iso(`entrypoint Query.HomeRoute`);';

    expect(transformIn(code, project, 'File.ts')).toBe(
      [
        'import _HomeRoute from "./__isograph/Query/entrypoints/HomeRoute/entrypoint.ts";',
        'const a = _HomeRoute;',
      ].join('\n'),
    );
  });

  test('should prefix ./ when the artifact is below the file', () => {
    const outputProject = projectWithConfig({
      source_files: ['src/**'],
      output_directory: 'src/generated',
    });
    const code = 'const a = iso(`entrypoint Query.HomeRoute`);';

    expect(transformIn(code, outputProject, 'File.ts')).toBe(
      [
        'import _HomeRoute from "./src/generated/__isograph/Query/entrypoints/HomeRoute/entrypoint.ts";',
        'const a = _HomeRoute;',
      ].join('\n'),
    );
  });

  test('should replace a called entity literal with undefined', () => {
    const code =
      'const A = iso(`entity Owner`)<{ readonly id: string }>(); const B = iso(`\n  entity Owner\n`)();';

    expect(transformIn(code, project)).toBe(
      ['const A = void 0;', 'const B = void 0;'].join('\n'),
    );
  });

  test('should replace a called entity literal in a script with undefined', () => {
    const code = 'const A = iso(`entity Owner`)<{ readonly id: string }>();';

    expect(
      transformIn(
        code,
        project,
        'src/components/Home/Header/File.ts',
        'script',
      ),
    ).toBe('const A = void 0;');
  });

  test('should reject an entity literal that is not called with no arguments', () => {
    const message =
      'Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().';

    expect(() =>
      transformIn('const a = iso(`entity Owner`);', project),
    ).toThrow(message);
    expect(() =>
      transformIn('const a = iso(`entity Owner`)(f);', project),
    ).toThrow(message);
  });

  test('should remove a struct statement', () => {
    const code =
      'iso(`struct Cursor(String)`); const a = 1; function f() { iso(`struct Range(Number)`); }';

    expect(transformIn(code, project)).toBe(
      ['const a = 1;', 'function f() {}'].join('\n'),
    );
  });

  test('should replace a struct statement that is the body of another statement with an empty block', () => {
    expect(transformIn('if (x) iso(`struct Cursor(String)`);', project)).toBe(
      'if (x) {}',
    );
  });

  test('should reject a struct literal that is not a statement', () => {
    expect(() =>
      transformIn('const a = iso(`struct Cursor(String)`);', project),
    ).toThrow(
      'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);',
    );
  });

  test('should remove an enum statement', () => {
    const code = 'iso(`  enum Size { Compact, Full }`); const a = 1;';

    expect(transformIn(code, project)).toBe('const a = 1;');
  });

  test('should replace an enum statement that is the body of another statement with an empty block', () => {
    expect(transformIn('if (x) iso(`enum Void {}`);', project)).toBe(
      'if (x) {}',
    );
  });

  test('should reject an enum literal that is not a statement', () => {
    expect(() =>
      transformIn('const a = iso(`enum Void {}`);', project),
    ).toThrow(
      'Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);',
    );
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Query.HomeRoute`);';

    expect(() => transformIn(code, project)).toThrow(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  });

  test('should reject an unknown keyword before field text', () => {
    const code = 'export const p = iso(`unknown fieldx.y`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  });

  test('should reject a keyword joined to the type', () => {
    const code = 'export const p = iso(`fieldx.y`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  });

  test('a field call preserves the spread operator', () => {
    const code = 'const a = iso(`field Query.HomeRoute`)(...fields);';
    expect(transformIn(code, project)).toBe('const a = (x => x)(...fields);');
  });

  test.each(['', 'f, g'])('rejects a field call with (%s)', (args) => {
    const code = `const a = iso(\`field Query.HomeRoute\`)(${args});`;

    expect(() => transformIn(code, project)).toThrow(
      'Invalid iso tag usage. The iso function should be passed exactly one argument.',
    );
  });

  test('should reject a substitution', () => {
    const code = 'const a = iso(`field Query.${x} { id }`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'BabelPluginIsograph: Substitutions are not allowed in iso fragments.',
    );
  });

  test('should reject a project without a config', () => {
    const directory = fs.mkdtempSync(
      path.join(os.tmpdir(), 'isograph-babel-no-config-'),
    );
    projectDirectories.push(directory);

    expect(() =>
      transform('const a = 1;', {
        babelrc: false,
        configFile: false,
        filename: path.join(directory, 'File.ts'),
        plugins: [[plugin, { searchFrom: directory }]],
      }),
    ).toThrow(
      'No config found. Do you have a isograph.config.json file somewhere?',
    );
  });
});
