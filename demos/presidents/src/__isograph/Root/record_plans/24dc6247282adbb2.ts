import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../../data-layer/fields';
import Connection__record_plan__952f9c4e21c391af from '../../Connection/record_plans/952f9c4e21c391af';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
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
      nested: Connection__record_plan__952f9c4e21c391af,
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
