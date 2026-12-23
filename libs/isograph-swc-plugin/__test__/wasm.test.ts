import path from 'node:path';
import url from 'node:url';
import { transform } from '@swc/core';
import { describe, expect, test } from 'vitest';
import loadableFolders from '../../../crates/typescript_artifacts/tests/fixtures/loadable_folders.json';

const pluginPath = path.join(
  path.dirname(url.fileURLToPath(import.meta.url)),
  '..',
  'swc_isograph_plugin.wasm',
);

const rootDir = '/project';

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
      'export const a = iso(`loadable Root.HomeRoute`);',
      { root_dir: rootDir, config: { source_files: ['src/**'] } },
    );

    expect(code).toBe(
      [
        'import _loadable__ed758a4e8b08adfe from "../../__isograph/loadables/ed758a4e8b08adfe/loadable.ts";',
        'export const a = _loadable__ed758a4e8b08adfe;',
        '',
      ].join('\n'),
    );
  });

  test.each(Object.entries(loadableFolders))(
    'the folder of %j is %s',
    async (text, folder) => {
      const { code } = await transformWithPlugin(`iso(\`${text}\`);`, {
        root_dir: rootDir,
        config: {},
      });

      expect(code).toContain(`/__isograph/loadables/${folder}/loadable.ts"`);
    },
  );

  test('a called field literal becomes its argument', async () => {
    const { code } = await transformWithPlugin(
      'export const HomeRoute = iso(`field Root.HomeRoute { id }`)(f);',
      { root_dir: rootDir, config: { output_directory: 'src' } },
    );

    expect(code).toBe('export const HomeRoute = f;\n');
  });

  test('a called entity literal becomes undefined', async () => {
    const { code } = await transformWithPlugin(
      'iso(`entity Owner`)();\nexport const a = iso(`entity Owner`)();',
      { root_dir: rootDir, config: {} },
    );

    expect(code).toBe('void 0;\nexport const a = void 0;\n');
  });

  test('a called entity literal with a backing type becomes undefined', async () => {
    const { code } = await transformWithPlugin(
      'export const Owner = iso(`entity Owner`)<{ readonly id: string }>();',
      { root_dir: rootDir, config: {} },
      '/project/src/components/HomeRoute.ts',
      'typescript',
    );

    expect(code).toBe('export const Owner = void 0;\n');
  });

  test('a called loadable stays a call of the import', async () => {
    const { code } = await transformWithPlugin(
      'export const a = iso(`loadable Root.HomeRoute`)(id);',
      { root_dir: rootDir, config: {} },
    );

    expect(code).toBe(
      [
        'import _loadable__ed758a4e8b08adfe from "../../__isograph/loadables/ed758a4e8b08adfe/loadable.ts";',
        'export const a = _loadable__ed758a4e8b08adfe(id);',
        '',
      ].join('\n'),
    );
  });

  test('an entity literal that is not called is an error', async () => {
    await expect(
      transformWithPlugin('const a = iso(`entity Owner`);', {
        root_dir: rootDir,
        config: {},
      }),
    ).rejects.toThrow(
      'Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().',
    );
  });

  test('invalid plugin options are an error', async () => {
    await expect(
      transformWithPlugin('const a = 1;', { config: {} }),
    ).rejects.toThrow('The Isograph SWC plugin options are invalid');
  });

  test('an invalid iso literal is an error', async () => {
    await expect(
      transformWithPlugin('const a = iso(`unknown Root.HomeRoute`);', {
        root_dir: rootDir,
        config: {},
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'loadable' or 'field'.",
    );
  });
});
