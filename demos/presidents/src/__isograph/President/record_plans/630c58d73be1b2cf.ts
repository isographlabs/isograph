import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { disposableOpaque, readFields, wholeRecord } from '@isograph/runtime';
import { facts as President__facts__resolver } from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      field: disposableOpaque(President__facts__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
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
