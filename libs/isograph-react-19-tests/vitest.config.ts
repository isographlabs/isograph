import { defineConfig } from 'vitest/config';

export default defineConfig({
  // The hooks would otherwise import the React 18 of their own package.
  resolve: { dedupe: ['react'] },
  test: { environment: 'happy-dom' },
});
