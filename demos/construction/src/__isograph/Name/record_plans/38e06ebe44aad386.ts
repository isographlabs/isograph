import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../HomePage';
import String__record_plan__8422564c4e44ff90 from '../../String/record_plans/8422564c4e44ff90';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  selectionSets: [
    [
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
  steps: [
    {
      args: [],
      data: null,
      field: Name__asString__resolver,
      kind: 'ConstructField',
      nested: String__record_plan__8422564c4e44ff90,
      selectedWithoutSelectionSet: false,
    },
  ],
});
