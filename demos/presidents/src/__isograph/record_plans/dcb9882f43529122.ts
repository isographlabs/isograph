import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData, wholeRecord } from '@isograph/runtime';
import { NameplateControls as President__NameplateControls__resolver } from '../../application/components/NameplateControls.tsx';
import { Portrait as President__Portrait__resolver } from '../../application/components/Portrait.tsx';
import { RevealFunFact as President__RevealFunFact__resolver } from '../../application/components/RevealFunFact.tsx';
import { TabTitle as President__TabTitle__resolver } from '../../application/components/TabTitle.ts';
import {
  ZoomControls as President__ZoomControls__resolver,
  ZoomablePortrait as President__ZoomablePortrait__resolver,
} from '../../application/components/ZoomablePortrait.tsx';
import {
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  zoom as President__zoom__resolver,
} from '../../data-layer/fields.ts';
import record_plan__2bd69ad8cacc840d from './2bd69ad8cacc840d';
import record_plan__c91c4e5aea184eb6 from './c91c4e5aea184eb6';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      name: 'President.isFavorite',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      name: 'President.NameplateControls',
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      name: 'President.name',
      args: [],
      data: null,
      nested: record_plan__2bd69ad8cacc840d,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      name: 'President.portraitCredit',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'Loadable',
      plan: record_plan__c91c4e5aea184eb6,
      parameterCount: 0,
      capturedVariables: [],
      capturedValues: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      name: 'President.RevealFunFact',
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 5,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__TabTitle__resolver,
      name: 'President.TabTitle',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      name: 'President.portraitUrl',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 8,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      name: 'President.Portrait',
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 9,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      name: 'President.zoom',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      name: 'President.ZoomControls',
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
      field: President__ZoomablePortrait__resolver,
      name: 'President.ZoomablePortrait',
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
        valueIndex: 1,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 3,
      },
      {
        alias: 'portraitCredit' as SelectionName,
        valueIndex: 4,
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
