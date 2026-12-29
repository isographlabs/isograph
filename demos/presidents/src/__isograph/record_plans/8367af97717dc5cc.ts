import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import { fetchTerm as TermRef__fetch__resolver } from '../../data-layer/fields.ts';
import record_plan__523e8d505beaca1f from './523e8d505beaca1f';
import record_plan__9b0090841737cd6b from './9b0090841737cd6b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__523e8d505beaca1f,
      additions: [],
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
      additions: [],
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
