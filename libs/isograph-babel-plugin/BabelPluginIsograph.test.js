import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { transform, transformFromAstSync, types } from '@babel/core';
import { afterAll, describe, expect, test } from 'vitest';
import artifactFolders from '../../crates/isograph_config/tests/fixtures/artifact_folders.json';
import isoCalls from '../../crates/iso_calls/tests/fixtures/iso_calls.json';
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

  test.each(isoCalls)(
    'the example $source is replaced or has its first mistake',
    ({ source, ignored, mistakes: [mistake] }) => {
      if (mistake != null) {
        expect(() => transformIn(source, project)).toThrow(mistake);
        return;
      }
      const templates = transformIn(source, project).matchAll(/`([^`]*)`/g);
      expect(Array.from(templates, ([, text]) => text)).toEqual(ignored);
    },
  );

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

  test('a file needs a name', () => {
    expect(() =>
      transform('iso(`fn() => HomeRoute`);', {
        babelrc: false,
        plugins: [[plugin, { searchFrom: project }]],
      }),
    ).toThrow('needs the name of the file');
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
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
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

  test.each(Object.entries(artifactFolders))(
    'the artifact folder of the output directory %j is %s',
    (output_directory, folder) => {
      const outputProject = projectWithConfig({
        source_files: [],
        output_directory,
      });
      const prefix = folder.startsWith('../') ? '' : './';
      expect(
        transformIn('iso(`fn() => HomeRoute`);', outputProject, 'File.ts'),
      ).toContain(`"${prefix}${folder}/loadables/`);
    },
  );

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

  test('should replace an entity literal called with a comparison with the comparison', () => {
    const code =
      'export const Draft = iso(`entity Draft`)<DraftValue>((a, b) => a.id === b.id);';

    expect(transformIn(code, project)).toBe(
      'export const Draft = (a, b) => a.id === b.id;',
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

  test('should remove an enum statement', () => {
    const code = 'iso(`  enum Size { Compact, Full }`); const a = 1;';

    expect(transformIn(code, project)).toBe('const a = 1;');
  });

  test('should replace an enum statement that is the body of another statement with an empty block', () => {
    expect(transformIn('if (x) iso(`enum Void {}`);', project)).toBe(
      'if (x) {}',
    );
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Root.HomeRoute`);';

    expect(() => transformIn(code, project)).toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
    );
  });

  test('should reject an unknown keyword before field text', () => {
    const code = 'export const p = iso(`unknown fieldx.y`)(f);';

    expect(() => transformIn(code, project)).toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
    );
  });

  test.each(['fieldx.y', 'fnx'])(
    'should reject the joined keyword in %s',
    (text) => {
      const code = `export const p = iso(\`${text}\`)(f);`;

      expect(() => transformIn(code, project)).toThrow(
        "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
      );
    },
  );

  test('a field call preserves the spread operator', () => {
    const code = 'const a = iso(`field Root.HomeRoute`)(...fields);';
    expect(transformIn(code, project)).toBe('const a = (x => x)(...fields);');
  });

  test.each([
    [
      'isograph.config.js',
      'module.exports = { source_files: [], output_directory: "gen" };',
    ],
    [
      'isograph.config.js',
      'export default { source_files: [], output_directory: "gen" };',
    ],
    [
      'isograph.config.ts',
      'const output_directory: string = "gen"; export default { source_files: [], output_directory };',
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
      'export default { source_files: [], output_directory: "gen" };',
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
          const config = JSON.stringify({
            source_files: [],
            output_directory: name,
          });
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

  test('the compiler evaluates a config with the same script', () => {
    const name = 'export_to_json.js';
    const compiler = path.join(__dirname, '../../crates/isograph_cli/src');

    expect(fs.readFileSync(path.join(__dirname, name), 'utf8')).toBe(
      fs.readFileSync(path.join(compiler, name), 'utf8'),
    );
  });

  test('a misspelled key in the config is an error', () => {
    const directory = projectWithConfig({ source_files: [], output_dir: 'a' });

    expect(() => transformIn('const a = 1;', directory)).toThrow(
      `${path.join(directory, 'isograph.config.json')}: The config is not valid: unknown field \`output_dir\``,
    );
  });

  test('an absolute output directory is an error', () => {
    const directory = projectWithConfig({
      source_files: [],
      output_directory: '/project/out',
    });

    expect(() => transformIn('const a = 1;', directory)).toThrow(
      '`output_directory` must be relative to the folder of the config: `/project/out` has a root or a drive letter',
    );
  });

  test('an empty config is an error', () => {
    const directory = projectWithConfigFiles({ 'isograph.config.json': '' });

    expect(() => transformIn('const a = 1;', directory)).toThrow(
      'The config is not valid: EOF while parsing',
    );
  });

  test('a call of an enum named iso is not replaced', () => {
    const code = 'enum iso { A } iso(`fn() => a`);';

    expect(transformIn(code, project)).toContain('iso(`fn() => a`)');
  });

  test('a letter outside ASCII is a part of the first word', () => {
    expect(() => transformIn('iso(`fné() => a`);', project)).toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
    );
  });

  test.each([
    ['a character outside the BMP', "const s = '😀é';"],
    ['a byte order mark and CRLF', '\ufeffconst s = 1;\r\n'],
    ['a shebang', '#!/usr/bin/env node\n'],
  ])('a call after %s is replaced', (_, before) => {
    expect(
      transformIn(`${before} const x = iso(\`field Root.x\`)(f);`, project),
    ).toContain('const x = f;');
  });

  test('syntax that only Babel can parse is an error in a file with a literal', () => {
    /** @param {string} code */
    const transformPipeline = (code) =>
      transform(code, {
        babelrc: false,
        configFile: false,
        filename: path.join(project, 'File.ts'),
        highlightCode: false,
        parserOpts: { plugins: [['pipelineOperator', { proposal: 'fsharp' }]] },
        plugins: [[plugin, { searchFrom: project }]],
      })?.code;

    expect(transformPipeline('// iso\nconst a = `b` |> f;')).toContain('|> f');
    expect(() =>
      transformPipeline('iso(`field Root.x`)(f);\nconst a = b |> f;'),
    ).toThrow('> 2 | const a = b |> f;');
    expect(() =>
      transformPipeline(
        "import { iso as other } from '@iso';\nconst a = `b` |> f;",
      ),
    ).toThrow('> 2 | const a = `b` |> f;');
  });

  test('a query after the name of a file does not change its syntax', () => {
    const result = transform('const x = iso(`field Root.x`)(() => <a>b</a>);', {
      babelrc: false,
      configFile: false,
      filename: path.join(project, 'File.tsx?split'),
      parserOpts: { plugins: ['jsx'] },
      plugins: [[plugin, { searchFrom: project }]],
    });

    expect(result?.code).toBe('const x = () => <a>b</a>;');
  });

  test('a question mark in the name of a folder is a part of the path', () => {
    const result = transform('iso(`fn() => a`);', {
      babelrc: false,
      configFile: false,
      filename: path.join(project, 'what?', 'File.ts'),
      plugins: [[plugin, { searchFrom: project }]],
    });

    expect(result?.code).toContain('"../__isograph/loadables/');
  });

  test('a file that makes SWC panic is an error, and the next file works', () => {
    const code = 'iso(`entity X`)(); const y = -`\\u`;';
    const ast = types.file(
      types.program([
        types.expressionStatement(
          types.callExpression(types.identifier('iso'), []),
        ),
      ]),
    );

    expect(() =>
      transformFromAstSync(ast, code, {
        babelrc: false,
        configFile: false,
        filename: path.join(project, 'File.ts'),
        plugins: [[plugin, { searchFrom: project }]],
      }),
    ).toThrow('The TypeScript parser panicked');
    expect(transformIn('const x = iso(`field Root.x`)(f);', project)).toBe(
      'const x = f;',
    );
  });

  test('a plugin that comes first in the list visits the replaced calls', () => {
    /** @type {string | undefined} */
    let visited;
    /** @type {import('@babel/core').PluginObj} */
    const other = {
      visitor: {
        Program(path) {
          visited = path.toString();
        },
      },
    };

    transform('const x = iso(`field Root.x`)(f);', {
      babelrc: false,
      configFile: false,
      filename: path.join(project, 'File.ts'),
      plugins: [other, [plugin, { searchFrom: project }]],
    });
    expect(visited).toBe('const x = f;');
  });

  test('a call that another plugin changed is an error', () => {
    /** @type {import('@babel/core').PluginObj} */
    const other = {
      pre(file) {
        file.path.node.body = [];
      },
      visitor: {},
    };

    expect(() =>
      transform('iso(`fn() => a`);', {
        babelrc: false,
        configFile: false,
        filename: path.join(project, 'File.ts'),
        plugins: [other, [plugin, { searchFrom: project }]],
      }),
    ).toThrow('Another plugin changed the file before it');
  });

  test('a missing WASM file is an error that names the command', () => {
    const directory = projectWithConfig({});
    const copy = path.join(directory, 'isoCompiler.js');
    fs.copyFileSync(path.join(__dirname, 'isoCompiler.js'), copy);

    expect(() => createRequire(copy)(copy)).toThrow(
      '`pnpm --filter @isograph/babel-plugin build` creates it',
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
      'No config found. Do you have an isograph.config.json, isograph.config.js or isograph.config.ts file somewhere?',
    );
  });
});
