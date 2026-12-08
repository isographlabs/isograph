import type { UserConfig } from 'vitest/config';
import { renameInternalFields } from './rename-fields.ts';

/**
 * The engine that the tests import as `../src/index`. `PICO_TARGET=development`
 * runs them against the module that `@isograph/pico/development` resolves to,
 * and `PICO_TARGET=default` against the one that `@isograph/pico` resolves to,
 * which renames internal fields. Both resolve through the package's exports,
 * the way a consumer's `import` does. For the default build, the tests' own
 * reads of internal fields are renamed with the same map. Both builds come
 * from `tsdown`, which the package's test scripts run first.
 */
export type PicoTarget = 'source' | 'development' | 'default';

export const picoTarget: PicoTarget = parseTarget(process.env['PICO_TARGET']);

function parseTarget(value: string | undefined): PicoTarget {
  switch (value) {
    case undefined:
    case 'source':
      return 'source';
    case 'development':
    case 'default':
      return value;
    default:
      throw new Error(
        `PICO_TARGET must be source, development or default, found ${value}`,
      );
  }
}

const specifiers: Record<Exclude<PicoTarget, 'source'>, string> = {
  development: '@isograph/pico/development',
  default: '@isograph/pico',
};

export function targetConfig(): Pick<UserConfig, 'resolve' | 'plugins'> {
  if (picoTarget === 'source') {
    return {};
  }
  return {
    resolve: {
      alias: [
        { find: /^\.\.\/src\/index$/, replacement: specifiers[picoTarget] },
      ],
    },
    plugins:
      picoTarget === 'default'
        ? [
            {
              name: 'rename-internal-fields-in-tests',
              enforce: 'pre',
              async transform(code, id) {
                if (!/\/test(-random|-exhaustive)?\/[^/]+\.ts$/.test(id)) {
                  return null;
                }
                return renameInternalFields(code, id);
              },
            },
          ]
        : [],
  };
}
