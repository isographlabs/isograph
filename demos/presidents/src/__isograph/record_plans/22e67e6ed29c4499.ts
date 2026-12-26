import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import {
  endCursor as PageInfo__endCursor__resolver,
  hasNextPage as PageInfo__hasNextPage__resolver,
} from '../../data-layer/connection.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: PageInfo__endCursor__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: PageInfo__hasNextPage__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'endCursor' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'hasNextPage' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
