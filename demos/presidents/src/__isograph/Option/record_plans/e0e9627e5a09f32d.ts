import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asSome as Option__asSome$President__resolver } from '../../../data-layer/fields';
import President__record_plan__cd4beeafbff6ca8f from '../../President/record_plans/cd4beeafbff6ca8f';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Option__asSome$President__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__cd4beeafbff6ca8f,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'asSome' as SelectionName,
        valueIndex: 0,
      },
    ],
    [
      {
        alias: 'asSome' as SelectionName,
        valueIndex: 1,
      },
    ],
  ],
});
