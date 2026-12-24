import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { medicalReason as Medical__reason__resolver } from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Medical.reason',
      field: Medical__reason__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'reason' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
