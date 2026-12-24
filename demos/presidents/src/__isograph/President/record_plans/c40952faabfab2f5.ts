import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { NameplateControls as President__NameplateControls__resolver } from '../../../application/components/NameplateControls';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { RevealFunFact as President__RevealFunFact__resolver } from '../../../application/components/RevealFunFact';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  ZoomControls as President__ZoomControls__resolver,
  ZoomablePortrait as President__ZoomablePortrait__resolver,
} from '../../../application/components/ZoomablePortrait';
import {
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  zoom as President__zoom__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__11a01b0949fd2786 from '../../Name/record_plans/11a01b0949fd2786';
import President__record_plan__ea0584c2dd65aed3 from './ea0584c2dd65aed3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'Loadable',
      plan: President__record_plan__ea0584c2dd65aed3,
      captured: [],
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.isFavorite',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.NameplateControls',
      field: President__NameplateControls__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 1,
        },
      ],
    },
    {
      kind: 'ConstructField',
      name: 'President.name',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: Name__record_plan__11a01b0949fd2786,
    },
    {
      kind: 'ConstructField',
      name: 'President.portraitCredit',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.RevealFunFact',
      field: President__RevealFunFact__resolver,
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      name: 'President.TabTitle',
      field: President__TabTitle__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
    {
      kind: 'ConstructField',
      name: 'President.portraitUrl',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'SelectionSet',
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 5,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 8,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.Portrait',
      field: President__Portrait__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 9,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.zoom',
      field: President__zoom__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.ZoomControls',
      field: President__ZoomControls__resolver,
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'President.ZoomablePortrait',
      field: President__ZoomablePortrait__resolver,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 10,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 12,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'NameplateControls' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 4,
      },
      {
        alias: 'portraitCredit' as SelectionName,
        valueIndex: 5,
      },
    ]),
    readFields([
      {
        alias: 'RevealFunFact' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 13,
      },
    ]),
  ],
});
