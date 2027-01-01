import type { SidebarsConfig } from '@docusaurus/plugin-content-docs';

/**
 * Creating a sidebar enables you to:
 - create an ordered group of docs
 - render a sidebar for each doc of that group
 - provide next/previous navigation

 The sidebars can be generated from the filesystem, or explicitly defined here.

 Create as many sidebars as you want.
 */
const sidebars: SidebarsConfig = {
  documentationSidebar: [
    'index',
    'quickstart',
    'workflow',
    'isograph-config',
    'fields',
    'parameters',
    'external-data-sources',
    'match',
    'unwrapping',
    'loadable-fields',
    'refetching',
    'local-updates',
    'mutations',
    'pagination',
    'data-driven-dependencies',
    'faq',
    { type: 'link', label: 'Pico', href: '/pico/' },
    'presidents-demo',
    {
      type: 'category',
      label: 'Plugins',
      items: [
        'plugins/introduction',
        'plugins/graphql',
        'plugins/writing-a-plugin',
        'plugins/graphql-reference',
        'plugins/plugin-api',
      ],
    },
    {
      type: 'category',
      label: 'How Isograph works',
      items: [
        'how-isograph-works/compiler',
        'how-isograph-works/runtime',
        'how-isograph-works/generated-artifacts',
        'how-isograph-works/babel-plugin',
        'how-isograph-works/one-pager',
      ],
    },
    {
      type: 'category',
      label: 'Design docs',
      items: [
        'design-docs/mental-model',
        'design-docs/pico',
        'design-docs/event-model',
        'design-docs/incremental-compilation',
        'design-docs/isograph-data-model',
      ],
    },
    {
      type: 'category',
      label: 'Miscellaneous',
      items: [
        'isograph-rules',
        'syntax-highlighting',
        'development-workflow',
        'troubleshooting',
      ],
    },
  ],
};

export default sidebars;
