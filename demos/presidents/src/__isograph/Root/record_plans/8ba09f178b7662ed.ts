import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../../data-layer/fields';
import Connection__record_plan__ce71b9801ec7b29d from '../../Connection/record_plans/ce71b9801ec7b29d';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      name: 'Root.presidentsConnection',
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
      nested: Connection__record_plan__ce71b9801ec7b29d,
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
