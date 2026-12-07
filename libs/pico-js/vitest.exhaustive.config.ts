import { defineConfig } from 'vitest/config';
import { targetConfig } from './vitest.target.ts';

export default defineConfig({
  ...targetConfig(),
  test: { include: ['test-exhaustive/exhaustive.ts'], testTimeout: 86_400_000 },
});
