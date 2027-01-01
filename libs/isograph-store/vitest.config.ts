import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  resolve: {
    alias: {
      '@isograph/store': fileURLToPath(
        new URL('./src/index.ts', import.meta.url),
      ),
    },
  },
  test: { typecheck: { enabled: true, tsconfig: './tsconfig.test.json' } },
});
