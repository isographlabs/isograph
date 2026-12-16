import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  email as User__email__resolver,
  name as User__name__resolver,
} from '../../../HomePage';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: User__email__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: User__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'email' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1,
      },
    ],
  ],
});
