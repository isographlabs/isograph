import type { NestedPlan } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../data-layer/fields';
import String__record_plan__404a84e90ca963a3 from '../../String/record_plans/404a84e90ca963a3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: String__record_plan__404a84e90ca963a3,
    },
  ],
  selectionSets: [
    0,
  ],
});
