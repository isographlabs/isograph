import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import { fetchTerm as TermRef__fetch__resolver } from '../../data-layer/fields.ts';
import record_plan__9b0090841737cd6b from './9b0090841737cd6b';
import record_plan__f02a3474230f8cb3 from './f02a3474230f8cb3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__f02a3474230f8cb3,
    },
    {
      kind: 'ConstructField',
      field: TermRef__fetch__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
      nested: record_plan__9b0090841737cd6b,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
