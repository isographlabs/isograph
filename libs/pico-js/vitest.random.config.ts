import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { PICO_COUNT: 'false' },
  test: { include: ['test-random/random.ts'], testTimeout: 3_600_000 },
});
