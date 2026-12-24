import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  endCursor as PageInfo__endCursor__resolver,
  hasNextPage as PageInfo__hasNextPage__resolver,
} from '../../../data-layer/connection';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'PageInfo.endCursor',
      field: PageInfo__endCursor__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'PageInfo.hasNextPage',
      field: PageInfo__hasNextPage__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'endCursor' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'hasNextPage' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
