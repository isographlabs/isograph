import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asSome as Option__asSome$President__resolver } from '../../../data-layer/fields';
import President__record_plan__9a2377e193abafd8 from '../../President/record_plans/9a2377e193abafd8';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Option__asSome$President__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__9a2377e193abafd8,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'asSome' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
