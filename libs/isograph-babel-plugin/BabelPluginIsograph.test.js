import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { transform } from '@babel/core';
import { afterAll, describe, expect, test } from 'vitest';
import loadableFolders from '../../crates/typescript_artifacts/tests/fixtures/loadable_folders.json';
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
 * Writes a config into a new temp directory for each entry of `configs`, which
 * maps the name of the file to its text. The directory has a `tsx` that runs
 * Node, which removes the types itself.
 * @param {Record<string, string>} configs
 * @returns {string} the directory
 */
function projectWithConfigFiles(configs) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'isograph-babel-'));
  projectDirectories.push(directory);
  const tsx = path.join(directory, 'node_modules/tsx/dist');
  fs.mkdirSync(tsx, { recursive: true });
  fs.writeFileSync(
    path.join(tsx, 'cli.mjs'),
    `import { spawnSync } from 'node:child_process';
const args = process.argv.slice(2);
process.exit(spawnSync('node', args, { stdio: 'inherit' }).status);`,
  );
  Object.entries(configs).forEach(([name, text]) =>
    fs.writeFileSync(path.join(directory, name), text),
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

  test('loadable imports do not use another plugin’s scope data', () => {
    /** @type {import('@babel/core').PluginObj} */
    const other = {
      visitor: {
        Program(path) {
          path.scope.setData('imports', 'occupied');
        },
      },
    };
    const result = transform('iso(`fn() => HomeRoute`);', {
      babelrc: false,
      filename: 'Home.ts',
      plugins: [other, [plugin, { searchFrom: project }]],
    });
    expect(result?.code).toContain('/loadable.ts');
  });

  test('a loadable import needs a source filename', () => {
    expect(() =>
      transform('iso(`fn() => HomeRoute`);', {
        babelrc: false,
        plugins: [[plugin, { searchFrom: project }]],
      }),
    ).toThrow('needs a filename to import a function');
  });

  test('should return an identity for non called iso function', () => {
    const code = `
      export const HomeRoute = iso(\`
          field Root.HomeRoute @component {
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
          field Root.HomeRoute @component {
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
    const code = 'export const p = iso(`pointer Root.p to Pet { id }`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  });

  test('should transform a loadable in a module to an import', () => {
    const code = `function test() { const a=iso(\`fn() => HomeRoute\`); }`;

    expect(transformIn(code, project)).toBe(
      [
        'import _loadable from "../../../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'function test() {',
        '  const a = _loadable;',
        '}',
      ].join('\n'),
    );
  });

  test.each(Object.entries(loadableFolders))(
    'the folder of %j is %s',
    (text, folder) => {
      expect(transformIn(`iso(\`${text}\`);`, project)).toContain(
        `/__isograph/loadables/${folder}/loadable.ts"`,
      );
    },
  );

  test('should import a loadable once when it appears twice', () => {
    const code =
      'const a = iso(`fn() => HomeRoute`); const b = iso(`fn() => HomeRoute`);';

    expect(transformIn(code, project)).toBe(
      [
        'import _loadable from "../../../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'const a = _loadable;',
        'const b = _loadable;',
      ].join('\n'),
    );
  });

  test('should transform a loadable in a script to a require call', () => {
    const code = 'const a = iso(`fn() => HomeRoute`);';

    expect(
      transformIn(
        code,
        project,
        'src/components/Home/Header/File.ts',
        'script',
      ),
    ).toBe(
      'const a = require("../../../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts").default;',
    );
  });

  test('should resolve the artifact under output_directory', () => {
    const outputProject = projectWithConfig({
      source_files: ['src/**'],
      output_directory: 'src/generated',
    });
    const code = 'const a = iso(`fn() => HomeRoute`);';

    expect(transformIn(code, outputProject, 'src/pages/Home.ts')).toBe(
      [
        'import _loadable from "../generated/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'const a = _loadable;',
      ].join('\n'),
    );
  });

  test('should prefix ./ when the artifact is in the same folder', () => {
    const code = 'const a = iso(`fn() => HomeRoute`);';

    expect(transformIn(code, project, 'File.ts')).toBe(
      [
        'import _loadable from "./__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'const a = _loadable;',
      ].join('\n'),
    );
  });

  test('should prefix ./ when the artifact is below the file', () => {
    const outputProject = projectWithConfig({
      source_files: ['src/**'],
      output_directory: 'src/generated',
    });
    const code = 'const a = iso(`fn() => HomeRoute`);';

    expect(transformIn(code, outputProject, 'File.ts')).toBe(
      [
        'import _loadable from "./src/generated/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'const a = _loadable;',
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
    const code = 'const a = iso(`unknown Root.HomeRoute`);';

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

  test.each(['fieldx.y', 'fnx'])(
    'should reject the joined keyword in %s',
    (text) => {
      const code = `export const p = iso(\`${text}\`)(f);`;

      expect(() => transformIn(code, project)).toThrow(
        'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
      );
    },
  );

  test('a field call preserves the spread operator', () => {
    const code = 'const a = iso(`field Root.HomeRoute`)(...fields);';
    expect(transformIn(code, project)).toBe('const a = (x => x)(...fields);');
  });

  test.each(['', 'f, g'])('rejects a field call with (%s)', (args) => {
    const code = `const a = iso(\`field Root.HomeRoute\`)(${args});`;

    expect(() => transformIn(code, project)).toThrow(
      'Invalid iso tag usage. The iso function should be passed exactly one argument.',
    );
  });

  test('should reject a substitution', () => {
    const code = 'const a = iso(`field Root.${x} { id }`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      'BabelPluginIsograph: Substitutions are not allowed in iso fragments.',
    );
  });

  test.each([
    ['isograph.config.js', 'module.exports = { output_directory: "gen" };'],
    ['isograph.config.js', 'export default { output_directory: "gen" };'],
    [
      'isograph.config.ts',
      'const output_directory: string = "gen"; export default { output_directory };',
    ],
  ])('reads %s with the text %s', (name, text) => {
    const directory = projectWithConfigFiles({ [name]: text });

    expect(transformIn('iso(`fn() => HomeRoute`);', directory)).toContain(
      '/gen/__isograph/',
    );
  });

  test('reads a script config in a project without tsx', () => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'isograph-babel-'));
    projectDirectories.push(directory);
    fs.writeFileSync(
      path.join(directory, 'isograph.config.js'),
      'export default { output_directory: "gen" };',
    );

    expect(transformIn('iso(`fn() => HomeRoute`);', directory)).toContain(
      '/gen/__isograph/',
    );
  });

  test.each([
    ['isograph.config.json', ['json', 'js', 'ts']],
    ['isograph.config.js', ['js', 'ts']],
  ])('%s wins among the extensions %s', (winner, extensions) => {
    const directory = projectWithConfigFiles(
      Object.fromEntries(
        extensions.map((extension) => {
          const name = `isograph.config.${extension}`;
          const config = JSON.stringify({ output_directory: name });
          return [
            name,
            extension === 'json' ? config : `export default ${config};`,
          ];
        }),
      ),
    );

    expect(transformIn('iso(`fn() => HomeRoute`);', directory)).toContain(
      `/${winner}/__isograph/`,
    );
  });

  test('a config that throws is an error with its message', () => {
    const directory = projectWithConfigFiles({
      'isograph.config.js': 'throw new Error("no such setting");',
    });

    expect(() => transformIn('const a = 1;', directory)).toThrow(
      'no such setting',
    );
  });

  test('a config that prints other text is an error that names the config', () => {
    const name = 'isograph.config.js';
    const directory = projectWithConfigFiles({
      [name]: 'console.log("[dotenv] injecting env"); module.exports = {};',
    });

    expect(() => transformIn('const a = 1;', directory)).toThrow(
      `${path.join(directory, name)}: The config is not valid: `,
    );
  });

  test.each(['export_to_json.js', 'deno_export_to_json.js'])(
    'the compiler evaluates a config with the same %s',
    (name) => {
      const compiler = path.join(__dirname, '../../crates/isograph_cli/src');

      expect(fs.readFileSync(path.join(__dirname, name), 'utf8')).toBe(
        fs.readFileSync(path.join(compiler, name), 'utf8'),
      );
    },
  );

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
      'No config found. Do you have an isograph.config.json, isograph.config.js or isograph.config.ts file somewhere?',
    );
  });
});
