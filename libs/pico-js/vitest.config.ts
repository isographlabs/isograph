import { configDefaults, defineConfig } from 'vitest/config';
import { picoTarget, targetConfig } from './vitest.target.ts';

export default defineConfig({
  ...targetConfig(),
  test: {
    // rename-fields.test.ts tests the build's transform, which does not depend on the target.
    exclude:
      picoTarget === 'source'
        ? configDefaults.exclude
        : [...configDefaults.exclude, 'rename-fields.test.ts'],
    typecheck: { enabled: true, tsconfig: './tsconfig.test.json' },
    pool: 'forks',
    poolOptions: { forks: { execArgv: ['--expose-gc'] } },
  },
});
