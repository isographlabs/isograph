import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import {
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
} from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__birthplace__resolver,
      selfKey: 'id',
      args: [
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__funFact__resolver,
      selfKey: 'id',
      args: [
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'birthplace' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'funFact' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
