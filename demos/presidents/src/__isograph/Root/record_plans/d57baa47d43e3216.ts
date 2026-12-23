import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { allTerms as Root__allTerms__resolver } from '../../../data-layer/fields';
import Connection__record_plan__ce03d9fe96b7b788 from '../../Connection/record_plans/ce03d9fe96b7b788';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__allTerms__resolver,
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
        {
          kind: 'Variable',
          index: 1,
        },
      ],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Connection__record_plan__ce03d9fe96b7b788,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
