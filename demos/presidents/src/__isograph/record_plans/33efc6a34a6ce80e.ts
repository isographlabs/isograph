import { json as every_type__json__resolver } from '@isograph/json';
import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { uppercase as String__uppercase__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: every_type__json__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: String__uppercase__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'json' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'uppercase' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
