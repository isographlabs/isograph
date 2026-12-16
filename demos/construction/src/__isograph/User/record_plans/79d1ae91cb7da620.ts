import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  ManagerChain as User__ManagerChain__resolver,
  manager as User__manager__resolver,
} from '../../../ChainPage';
import { name as User__name__resolver } from '../../../HomePage';
import User__record_plan__79d1ae91cb7da620 from './79d1ae91cb7da620';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: User__manager__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: User__record_plan__79d1ae91cb7da620,
    },
    {
      kind: 'ConstructField',
      field: User__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: User__ManagerChain__resolver,
      args: [],
      data: [
        {
          alias: 'manager' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'ManagerChain' as SelectionName,
        valueIndex: 2,
      },
    ],
  ],
});
