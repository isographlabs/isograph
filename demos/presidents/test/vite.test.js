import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join, normalize } from 'node:path';
import { createServer } from 'vite';
import { expect, test } from 'vitest';

test('the dev server picks up edits to workspace source', async ({
  onTestFinished,
}) => {
  const demo = dirname(import.meta.dirname);
  const workspace = mkdtempSync(join(demo, 'vite-test-'));
  onTestFinished(() => rmSync(workspace, { recursive: true, force: true }));
  const root = join(workspace, 'demos/presidents');
  mkdirSync(root, { recursive: true });
  for (const file of ['vite.config.ts', 'tsconfig.json']) {
    copyFileSync(join(demo, file), join(root, file));
  }
  const source = join(workspace, 'libs/isograph-runtime/src/index.ts');
  mkdirSync(dirname(source), { recursive: true });
  writeFileSync(source, 'export const message = "before"');

  const updated = Promise.withResolvers();
  const server = await createServer({
    root,
    server: {
      watch: {
        // FSEvents can report the initial add before the watch is active.
        useFsEvents: false,
        ignoreInitial: false,
        // Vite restarts on initial add events for either config file.
        ignored: ['**/tsconfig.json', '**/vite.config.ts'],
      },
    },
    plugins: [
      {
        name: 'observe-edit',
        handleHotUpdate({ file }) {
          if (normalize(file) === source) updated.resolve();
        },
      },
    ],
  });
  onTestFinished(() => server.close());
  const watched = new Promise((resolve) => {
    server.watcher.on('add', (file) => {
      if (normalize(file) === source) resolve();
    });
  });
  const before = await server.transformRequest('@isograph/runtime');
  expect(before.code).toContain('before');
  await watched;
  writeFileSync(source, 'export const message = "after"');
  await updated.promise;
  const after = await server.transformRequest('@isograph/runtime');
  expect(after.code).toContain('after');
});
