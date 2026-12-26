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
import {
  ZoomControls as President__ZoomControls__resolver,
  ZoomablePortrait as President__ZoomablePortrait__resolver,
} from '../../application/components/ZoomablePortrait.tsx';
import { tabTitle as President__tabTitle__resolver } from '../../application/tabTitle.ts';
import {
  isFavorite as President__isFavorite__resolver,
  zoom as President__zoom__resolver,
} from '../../data-layer/fields.ts';
import record_plan__b4698603760800fd from './b4698603760800fd';
import record_plan__c5d20e45f259b72d from './c5d20e45f259b72d';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      identity: {
        name: 'President.isFavorite',
        equal: [],
      },
      selfKey: 'id',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      identity: {
        name: 'President.NameplateControls',
        equal: [],
      },
      selfKey: 'id',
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
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__b4698603760800fd,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitCredit'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitUrl'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      identity: null,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      identity: {
        name: 'President.Portrait',
        equal: [],
      },
      selfKey: 'id',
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
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      identity: {
        name: 'President.zoom',
        equal: [],
      },
      selfKey: 'id',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      identity: {
        name: 'President.ZoomControls',
        equal: [],
      },
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomablePortrait__resolver,
      identity: {
        name: 'President.ZoomablePortrait',
        equal: [],
      },
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__tabTitle__resolver,
      identity: {
        name: 'President.tabTitle',
        equal: [],
      },
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'Loadable',
      plan: record_plan__c5d20e45f259b72d,
      capturedVariables: [],
      capturedValues: [
        2 as ValueIndex,
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      identity: {
        name: 'President.RevealFunFact',
        equal: [],
      },
      selfKey: 'id',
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
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 10 as ValueIndex,
      },
      {
        alias: 'tabTitle' as SelectionName,
        valueIndex: 11 as ValueIndex,
      },
    ]),
  ],
});
