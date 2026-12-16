import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../data-layer/fields';
import String__record_plan__8422564c4e44ff90 from '../../String/record_plans/8422564c4e44ff90';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: String__record_plan__8422564c4e44ff90,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
