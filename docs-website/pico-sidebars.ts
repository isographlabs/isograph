import type { SidebarsConfig } from '@docusaurus/plugin-content-docs';

const sidebars: SidebarsConfig = {
  pico: [
    {
      type: 'category',
      label: 'Using Pico',
      collapsible: false,
      items: [
        { type: 'doc', id: 'pico-js/README', label: 'Introduction to Pico' },
        { type: 'link', href: '/pico/demos/', label: 'Demos' },
        { type: 'doc', id: 'pico-js/docs/api', label: 'Pico API reference' },
        {
          type: 'doc',
          id: 'pico-js/docs/advanced-usage',
          label: 'Advanced usage',
        },
        {
          type: 'doc',
          id: 'pico-js/docs/lifetimes',
          label: 'Node lifetimes and SSR',
        },
        {
          type: 'doc',
          id: 'pico-js/docs/disposing-nodes',
          label: 'Disposal and scheduling',
        },
        { type: 'doc', id: 'pico-js/docs/contracts', label: 'Contracts' },
        { type: 'doc', id: 'puchi/README', label: 'Puchi' },
      ],
    },
    {
      type: 'category',
      label: 'Design and performance',
      collapsible: false,
      items: [
        { type: 'doc', id: 'pico-js/docs/design', label: 'How Pico works' },
        { type: 'doc', id: 'pico-js/docs/performance', label: 'Performance' },
        { type: 'doc', id: 'pico-js/docs/correctness', label: 'Correctness' },
      ],
    },
  ],
};

export default sidebars;
