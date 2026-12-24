import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
} from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      name: 'President.birthplace',
      field: President__birthplace__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      name: 'President.funFact',
      field: President__funFact__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'SelectionSet',
      data: [
        {
          alias: 'birthplace' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'funFact' as SelectionName,
          valueIndex: 1,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
