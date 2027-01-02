import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react({ babel: { plugins: ['@isograph/babel-plugin'] } })],
  resolve: {
    alias: [
      {
        find: /^@isograph\/(disposable-types|react|react-disposable-state|reference-counted-pointer|runtime|store)$/,
        replacement: fileURLToPath(
          new URL('../../libs/isograph-$1/src/index.ts', import.meta.url),
        ),
      },
    ],
  },
  server: {
    host: '127.0.0.1',
    port: 5240,
    strictPort: true,
  },
});
