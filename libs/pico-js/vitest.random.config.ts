import { defineConfig } from 'vitest/config';
import { targetConfig } from './vitest.target.ts';

export default defineConfig({
  ...targetConfig(),
  test: { include: ['test-random/random.ts'], testTimeout: 3_600_000 },
});
