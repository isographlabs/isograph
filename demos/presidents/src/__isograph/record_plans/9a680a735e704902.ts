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
      name: 'President.birthplace',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__funFact__resolver,
      name: 'President.funFact',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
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
