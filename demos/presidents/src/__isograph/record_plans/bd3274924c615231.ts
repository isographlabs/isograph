import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  readFields,
  returnData,
  selectMember,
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
  zoom as President__zoom__resolver,
} from '../../data-layer/fields.ts';
import record_plan__7ceb4b5046400def from './7ceb4b5046400def';
import record_plan__9a680a735e704902 from './9a680a735e704902';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      name: 'President.isFavorite',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      name: 'President.NameplateControls',
      selfKey: null,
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
      field: selectMember('name'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__7ceb4b5046400def,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitCredit'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__TabTitle__resolver,
      name: 'President.TabTitle',
      selfKey: null,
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
      field: selectMember('portraitUrl'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      name: 'President.Portrait',
      selfKey: null,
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
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      name: 'President.zoom',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      name: 'President.ZoomControls',
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomablePortrait__resolver,
      name: 'President.ZoomablePortrait',
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
      ],
    },
    {
      kind: 'Loadable',
      plan: record_plan__9a680a735e704902,
      capturedVariables: [],
      capturedValues: [
        2 as ValueIndex,
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      name: 'President.RevealFunFact',
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 12 as ValueIndex,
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
        valueIndex: 13 as ValueIndex,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 11 as ValueIndex,
      },
    ]),
  ],
});
