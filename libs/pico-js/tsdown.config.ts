import { transform } from 'esbuild';
import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';
import { internalFieldNames } from './field-names.ts';
import { renameInternalFields } from './rename-fields.ts';

/**
 * The names of the properties that `code` reads or writes, including quoted
 * keys. esbuild's `mangleCache` reports every property it renames, so a
 * transform that may rename every property lists them all.
 */
async function propertyNames(code: string): Promise<Set<string>> {
  const result = await transform(code, {
    loader: 'js',
    mangleProps: /./,
    mangleQuoted: true,
    mangleCache: {},
  });
  return new Set(Object.keys(result.mangleCache ?? {}));
}

/**
 * esbuild uses a fixed `mangleCache` as given, so the build checks the map
 * itself. It fails when two fields share a short name, and when a short name
 * is also a property that the build does not rename.
 */
async function checkRenaming(code: string): Promise<void> {
  const fields = Object.keys(internalFieldNames);
  const shortNames = Object.values(internalFieldNames);
  const repeated = shortNames.filter(
    (name, index) => shortNames.indexOf(name) !== index,
  );
  if (repeated.length > 0) {
    throw new Error(
      `Internal fields share short names: ${repeated.join(', ')}`,
    );
  }
  const kept = [...(await propertyNames(code))].filter(
    (name) => !fields.includes(name),
  );
  const collisions = shortNames.filter((name) => kept.includes(name));
  if (collisions.length > 0) {
    throw new Error(
      `Short names collide with properties the build keeps: ${collisions.join(', ')}`,
    );
  }
}

const shared = {
  // The package's export conditions share one batch and scheduler across import and require.
  exports: false,
  inputOptions: { optimization: { inlineConst: true } },
  unbundle: false,
  sourcemap: true,
  dts: {
    build: true,
  },
} as const;

export default [
  // The default build, which renames internal fields (see field-names.ts).
  mergeConfig(baseConfig, {
    ...shared,
    plugins: [
      {
        name: 'rename-internal-fields',
        async renderChunk(code, chunk) {
          if (!/\.[cm]js$/.test(chunk.fileName)) {
            return null;
          }
          const result = await renameInternalFields(code, chunk.fileName);
          await checkRenaming(code);
          return { code: result.code, map: result.map };
        },
      },
    ],
  }),
  // The build at `@isograph/pico/development`, which keeps the field names of src.
  mergeConfig(baseConfig, {
    ...shared,
    outDir: 'dist/development',
  }),
];
