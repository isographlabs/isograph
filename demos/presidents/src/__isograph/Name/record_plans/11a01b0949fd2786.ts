import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../data-layer/fields';
import String__record_plan__062e08cc45ae75fc from '../../String/record_plans/062e08cc45ae75fc';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Name.asString',
      field: Name__asString__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: String__record_plan__062e08cc45ae75fc,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
