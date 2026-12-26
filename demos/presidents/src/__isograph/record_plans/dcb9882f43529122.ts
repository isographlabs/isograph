import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  loadable,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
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
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      nested: record_plan__2bd69ad8cacc840d,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: loadable(record_plan__c91c4e5aea184eb6),
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__TabTitle__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomablePortrait__resolver,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 12 as ValueIndex,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'NameplateControls' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
      {
        alias: 'portraitCredit' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'RevealFunFact' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 13 as ValueIndex,
      },
    ]),
  ],
});
