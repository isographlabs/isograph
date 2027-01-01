import { execFileSync } from 'node:child_process';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import type { Plugin } from '@docusaurus/types';
import { demos, trafficDemo } from '../src/data/picoDemos';

const pages = [
  ...demos,
  {
    ...trafficDemo,
    title: 'How drivers choose a route',
    slug: 'traffic/routing/',
    description:
      'Adjust road travel times and watch how drivers choose their next turn and share route searches in the traffic control demo.',
  },
];

function escapeAttribute(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('"', '&quot;')
    .replaceAll('<', '&lt;');
}

export default function picoDemos(): Plugin {
  return {
    name: 'pico-demos',
    async postBuild({ siteDir, outDir, siteConfig }) {
      const demoDir = path.join(outDir, 'pico/demos/play');
      await mkdir(demoDir, { recursive: true });
      execFileSync('tar', [
        '-xzf',
        path.join(siteDir, 'vendor/pico-demos.tar.gz'),
        '-C',
        demoDir,
      ]);

      const siteUrl = new URL(siteConfig.baseUrl, siteConfig.url);
      for (const { title, slug, description, image, imageAlt } of pages) {
        const file = path.join(demoDir, slug, 'index.html');
        const html = await readFile(file, 'utf8');
        const url = new URL(`pico/demos/play/${slug}`, siteUrl).href;
        const imageUrl = new URL(`img/pico-demos/${image}.jpg`, siteUrl).href;
        const tags = [
          `<link rel="canonical" href="${escapeAttribute(url)}">`,
          `<meta name="description" content="${escapeAttribute(description)}">`,
          `<meta property="og:title" content="${escapeAttribute(title)}">`,
          `<meta property="og:description" content="${escapeAttribute(description)}">`,
          '<meta property="og:site_name" content="Isograph">',
          '<meta property="og:type" content="website">',
          `<meta property="og:url" content="${escapeAttribute(url)}">`,
          `<meta property="og:image" content="${escapeAttribute(imageUrl)}">`,
          `<meta property="og:image:alt" content="${escapeAttribute(imageAlt)}">`,
          '<meta property="og:image:width" content="800">',
          '<meta property="og:image:height" content="400">',
          '<meta name="twitter:card" content="summary_large_image">',
          '<meta name="twitter:site" content="@isographlabs">',
          `<meta name="twitter:image:alt" content="${escapeAttribute(imageAlt)}">`,
          `<meta name="twitter:image" content="${escapeAttribute(imageUrl)}">`,
        ];
        if (!html.includes('</head>')) {
          throw new Error(`Missing </head> in ${file}`);
        }
        await writeFile(
          file,
          html.replace('</head>', `${tags.join('\n')}\n</head>`),
        );
      }
    },
  };
}
