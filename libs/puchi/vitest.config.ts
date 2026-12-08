import { defineConfig } from 'vitest/config';

/**
 * `PICO_TARGET=development` runs Puchi's tests against Pico's readable build
 * by aliasing `@isograph/pico` to `@isograph/pico/development`, as a consumer's
 * bundler would. `PICO_TARGET=default`, or no target, resolves
 * `@isograph/pico` to its default build, which renames internal fields.
 */
const target = process.env['PICO_TARGET'];
if (target !== undefined && target !== 'development' && target !== 'default') {
  throw new Error(
    `PICO_TARGET must be development or default, found ${target}`,
  );
}

export default defineConfig({
  resolve:
    target === 'development'
      ? {
          alias: [
            {
              find: /^@isograph\/pico$/,
              replacement: '@isograph/pico/development',
            },
          ],
        }
      : {},
});
