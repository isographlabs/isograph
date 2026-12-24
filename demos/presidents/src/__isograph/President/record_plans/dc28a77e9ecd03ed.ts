import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import {
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
} from '../../../data-layer/fields';
import President__record_plan__8498e0db37537d18 from './8498e0db37537d18';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'Loadable',
      plan: President__record_plan__8498e0db37537d18,
      captured: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 4,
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
          valueIndex: 1,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 5,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__birthplace__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__funFact__resolver,
      args: [],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2,
      },
    ]),
    readFields([
      {
        alias: 'birthplace' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'funFact' as SelectionName,
        valueIndex: 8,
      },
      {
        alias: 'loadFunFact' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
