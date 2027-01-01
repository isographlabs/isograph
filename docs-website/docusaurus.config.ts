import type * as Preset from '@docusaurus/preset-classic';
import type { Config } from '@docusaurus/types';
import { themes as prismThemes } from 'prism-react-renderer';

import inlineCss from './plugins/inlineCss';
import isoTokens from './plugins/isoTokens';
import picoDemos from './plugins/picoDemoPages';

const lightTheme = prismThemes.oneLight;
lightTheme.plain.backgroundColor = 'rgba(0, 0, 0, 0.02)';

// The URL of a deployment other than isograph.dev. Such a deployment is a
// second copy of the site, and search engines must not index it.
const alternateSiteUrl =
  process.env.DOCS_SITE_URL === '' ? undefined : process.env.DOCS_SITE_URL;

const config: Config = {
  title: 'Isograph',
  tagline: 'The compiler for your UI',
  favicon: 'img/isograph_logo.ico',

  url: alternateSiteUrl ?? 'https://isograph.dev/',
  baseUrl: '/',
  trailingSlash: true,
  noIndex: alternateSiteUrl !== undefined,

  organizationName: 'isographlabs',
  projectName: 'isograph',
  deploymentBranch: 'gh-pages',

  onBrokenLinks: 'throw',
  onBrokenMarkdownLinks: 'throw',

  staticDirectories: ['static'],

  // Even if you don't use internationalization, you can use this field to set
  // useful metadata like html lang. For example, if your site is Chinese, you
  // may want to replace "en" with "zh-Hans".
  i18n: {
    defaultLocale: 'en',
    locales: ['en'],
  },

  plugins: [
    inlineCss,
    picoDemos,
    [
      '@docusaurus/plugin-content-docs',
      {
        id: 'pico',
        path: '../libs',
        include: ['pico-js/README.md', 'pico-js/docs/*.md', 'puchi/README.md'],
        routeBasePath: 'pico',
        sidebarPath: './pico-sidebars.ts',
      },
    ],
  ],

  presets: [
    [
      'classic',
      {
        docs: {
          sidebarPath: './sidebars.ts',
          remarkPlugins: [isoTokens],
        },
        blog: {
          showReadingTime: false,
          remarkPlugins: [isoTokens],
        },
        pages: {
          remarkPlugins: [isoTokens],
        },
        theme: {
          customCss: './src/css/custom.css',
        },
        gtag: {
          trackingID: 'G-NK6B9SYH0R',
          anonymizeIP: true,
        },
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    image: 'img/isograph-social.png',

    metadata: [
      {
        name: 'keywords',
        content:
          'Isograph, GraphQL, React, data, JavaScript, framework, compiler',
      },
      {
        property: 'og:type',
        content: 'website',
      },
      {
        property: 'og:site_name',
        content: 'Isograph',
      },
      {
        name: 'twitter:site',
        content: '@isographlabs',
      },
    ],

    navbar: {
      title: 'Isograph',
      logo: {
        alt: 'Isograph Logo',
        src: 'img/logo/letter-light.svg',
        srcDark: 'img/logo/letter-dark.svg',
      },
      items: [
        {
          type: 'docSidebar',
          sidebarId: 'documentationSidebar',
          position: 'left',
          label: 'Documentation',
        },
        { to: '/pico/', label: 'Pico', position: 'left' },
        { to: '/blog', label: 'Blog', position: 'left' },
        {
          href: 'https://discord.gg/qcHUxb6deQ',
          label: 'Discord',
          position: 'right',
        },
        {
          href: 'https://github.com/isographlabs/isograph',
          label: 'GitHub',
          position: 'right',
        },
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {
          title: 'Docs',
          items: [
            {
              label: 'Tutorial',
              to: '/docs/',
            },
            {
              label: 'Quickstart',
              to: '/docs/quickstart',
            },
          ],
        },
        {
          title: 'Community',
          items: [
            {
              label: 'Discord',
              href: 'https://discord.gg/qcHUxb6deQ',
            },
            {
              label: 'Twitter',
              href: 'https://twitter.com/isographlabs',
            },
          ],
        },
        {
          title: 'More',
          items: [
            {
              label: 'Blog',
              to: '/blog',
            },
            {
              label: 'GitHub',
              href: 'https://github.com/isographlabs/isograph',
            },
          ],
        },
      ],
      copyright: `Isograph is copyright © ${new Date().getFullYear()} Robert Balicki.\n
      Isograph™ is a trademark of Robert Balicki.`,
    },
    prism: {
      additionalLanguages: ['bash', 'toml'],
      theme: lightTheme,
      darkTheme: prismThemes.oneDark,
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
