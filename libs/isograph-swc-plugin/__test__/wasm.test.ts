import path from 'node:path';
import url from 'node:url';
import { transform } from '@swc/core';
import { describe, expect, test } from 'vitest';
import isoCalls from '../../../crates/iso_calls/tests/fixtures/iso_calls.json';
import loadableFolders from '../../../crates/typescript_artifacts/tests/fixtures/loadable_folders.json';

const pluginPath = path.join(
  path.dirname(url.fileURLToPath(import.meta.url)),
  '..',
  'swc_isograph_plugin.wasm',
);

const rootDir = '/project';
const config = { source_files: ['src/**'] };

function transformWithPlugin(
  code: string,
  pluginOptions: Record<string, unknown>,
  filename = '/project/src/components/HomeRoute.js',
  syntax: 'ecmascript' | 'typescript' = 'ecmascript',
) {
  return transform(code, {
    filename,
    isModule: true,
    jsc: {
      parser: { syntax },
      target: 'es2018',
      experimental: { plugins: [[pluginPath, pluginOptions]] },
    },
  });
}

describe('the swc_isograph_plugin wasm under @swc/core', () => {
  test('a loadable becomes a hoisted import', async () => {
    const { code } = await transformWithPlugin(
      'export const a = iso(`fn() => HomeRoute`);',
      { root_dir: rootDir, config },
    );

    expect(code).toBe(
      [
        'import _loadable__ec89c1d503b6a7b9 from "../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'export const a = _loadable__ec89c1d503b6a7b9;',
        '',
      ].join('\n'),
    );
  });

  test.each(Object.entries(loadableFolders))(
    'the folder of %j is %s',
    async (text, folder) => {
      const { code } = await transformWithPlugin(`iso(\`${text}\`);`, {
        root_dir: rootDir,
        config,
      });

      expect(code).toContain(`/__isograph/loadables/${folder}/loadable.ts"`);
    },
  );

  // SWC removes the TypeScript syntax before it runs the plugin.
  test.each(isoCalls)(
    'the example $source is replaced or has its mistake',
    async ({ source, ignored, mistakes }) => {
      const result = transformWithPlugin(
        source,
        { root_dir: rootDir, config },
        '/project/src/components/HomeRoute.ts',
        'typescript',
      );
      if (mistakes.length > 0) {
        await expect(result).rejects.toThrow(mistakes[0]);
        return;
      }
      const templates = (await result).code.matchAll(/`([^`]*)`/g);
      expect(Array.from(templates, ([, text]) => text)).toEqual(ignored);
    },
  );

  test('a called field literal becomes its argument', async () => {
    const { code } = await transformWithPlugin(
      'export const HomeRoute = iso(`field Root.HomeRoute { id }`)(f);',
      { root_dir: rootDir, config: { ...config, output_directory: 'src' } },
    );

    expect(code).toBe('export const HomeRoute = f;\n');
  });

  test('a called entity literal becomes undefined', async () => {
    const { code } = await transformWithPlugin(
      'iso(`entity Owner`)();\nexport const a = iso(`entity Owner`)();',
      { root_dir: rootDir, config },
    );

    expect(code).toBe('void 0;\nexport const a = void 0;\n');
  });

  test('a called entity literal with a backing type becomes undefined', async () => {
    const { code } = await transformWithPlugin(
      'export const Owner = iso(`entity Owner`)<{ readonly id: string }>();',
      { root_dir: rootDir, config },
      '/project/src/components/HomeRoute.ts',
      'typescript',
    );

    expect(code).toBe('export const Owner = void 0;\n');
  });

  test('a called loadable stays a call of the import', async () => {
    const { code } = await transformWithPlugin(
      'export const a = iso(`fn() => HomeRoute`)(id);',
      { root_dir: rootDir, config },
    );

    expect(code).toBe(
      [
        'import _loadable__ec89c1d503b6a7b9 from "../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";',
        'export const a = _loadable__ec89c1d503b6a7b9(id);',
        '',
      ].join('\n'),
    );
  });

  test('an entity literal that is not called is an error', async () => {
    await expect(
      transformWithPlugin('const a = iso(`entity Owner`);', {
        root_dir: rootDir,
        config,
      }),
    ).rejects.toThrow(
      'Invalid iso tag usage. An entity literal must be called with no argument or with a function that compares two values: iso(`entity Name`)<BackingType>().',
    );
  });

  test('invalid plugin options are an error', async () => {
    await expect(
      transformWithPlugin('const a = 1;', { config }),
    ).rejects.toThrow('The Isograph SWC plugin options are invalid');
  });

  test('a misspelled key in the config is an error', async () => {
    await expect(
      transformWithPlugin('const a = 1;', {
        root_dir: rootDir,
        config: { ...config, output_dir: 'src' },
      }),
    ).rejects.toThrow('unknown field `output_dir`');
  });

  test('an absolute output directory is an error', async () => {
    await expect(
      transformWithPlugin('const a = 1;', {
        root_dir: rootDir,
        config: { ...config, output_directory: '/project/out' },
      }),
    ).rejects.toThrow(
      '`output_directory` must be relative to the folder of the config: `/project/out` has a root or a drive letter',
    );
  });

  test('an invalid iso literal is an error', async () => {
    await expect(
      transformWithPlugin('const a = iso(`unknown Root.HomeRoute`);', {
        root_dir: rootDir,
        config,
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
    );
  });
});
