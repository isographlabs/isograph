import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { PICO_COUNT: 'false' },
  test: { include: ['test-exhaustive/exhaustive.ts'], testTimeout: 86_400_000 },
});
