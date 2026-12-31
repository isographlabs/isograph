import type { Plugin } from '@docusaurus/types';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';

/**
 * Puts the CSS into each page. A browser can keep a page for some minutes, and
 * the next deployment removes the CSS file that this page links to. The page
 * would then have no styles.
 */
export default function inlineCss(): Plugin {
  return {
    name: 'inline-css',
    async postBuild({ outDir }) {
      const styles = await Promise.all(
        (await readdir(path.join(outDir, 'assets/css'))).map(async (file) => ({
          link: `<link rel="stylesheet" href="/assets/css/${file}">`,
          css: await readFile(path.join(outDir, 'assets/css', file), 'utf8'),
        })),
      );
      const files = await readdir(outDir, { recursive: true });
      await Promise.all(
        files
          .filter((file) => file.endsWith('.html'))
          .map(async (file) => {
            const page = path.join(outDir, file);
            const html = await readFile(page, 'utf8');
            const inlined = styles.reduce(
              (html, { link, css }) =>
                html.replace(link, () => `<style>${css}</style>`),
              html,
            );
            // `picoDemos` changes its own pages at the same time.
            if (inlined !== html) {
              await writeFile(page, inlined);
            }
          }),
      );
    },
  };
}
