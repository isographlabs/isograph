import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';
import { compilerOptions } from './tsconfig.json';

const workspaceSources = Object.entries(compilerOptions.paths).flatMap(
  ([find, paths]) =>
    paths.map((path) => ({
      find,
      replacement: fileURLToPath(new URL(path, import.meta.url)),
    })),
);

export default defineConfig({
  plugins: [react({ babel: { plugins: ['@isograph/babel-plugin'] } })],
  resolve: { alias: workspaceSources },
  server: {
    port: 5200,
    strictPort: true,
    proxy: { '/graphql': 'http://localhost:4100' },
  },
});
