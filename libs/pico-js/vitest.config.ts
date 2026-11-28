import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { PICO_COUNT: 'false' },
  test: {
    typecheck: { enabled: true, tsconfig: './tsconfig.test.json' },
    pool: 'forks',
    poolOptions: { forks: { execArgv: ['--expose-gc'] } },
  },
});
