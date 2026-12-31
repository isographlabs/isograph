import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { mergeConfig, type Plugin } from 'vite';
import { defineConfig } from 'vitest/config';
import viteConfig from './vite.config';

const crates = fileURLToPath(new URL('../../crates/', import.meta.url));
const fixtures = `${crates}isograph_cli/tests/fixtures/compile/`;

/**
 * Loads a generated file of a compile fixture, such as `loadable.ts`, from
 * `loadable.ts.expected`.
 */
const compileFixtures: Plugin = {
  name: 'compile-fixtures',
  enforce: 'pre',
  resolveId(source, importer = '') {
    const path = resolve(dirname(importer), source);
    if (!path.startsWith(fixtures)) {
      return null;
    }
    const file = path.endsWith('.ts') ? path : `${path}.ts`;
    // These two files are equal in every project, so no fixture has them.
    const shared = /\/plugins\/graphql\/((?:store|fetch)\.ts)$/.exec(file);
    if (shared != null) {
      return `${crates}graphql_plugin/src/${shared[1]}`;
    }
    return existsSync(file) || existsSync(`${file}.expected`) ? file : null;
  },
  load(id) {
    if (!id.startsWith(fixtures)) {
      return null;
    }
    if (id.includes('/__isograph/')) {
      return readFileSync(`${id}.expected`, 'utf8');
    }
    // The Babel plugin has the config of the demo, and not of the fixture. It
    // would replace the call around a field with the function of the field.
    return readFileSync(id, 'utf8').replaceAll(
      'iso(`',
      '((_: string) => (value?: unknown) => value)(`',
    );
  },
};

export default mergeConfig(
  viteConfig,
  defineConfig({ plugins: [compileFixtures] }),
);
