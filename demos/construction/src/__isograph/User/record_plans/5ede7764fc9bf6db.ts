import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  ManagerChain as User__ManagerChain__resolver,
  manager as User__manager__resolver,
} from '../../../ChainPage';
import {
  email as User__email__resolver,
  name as User__name__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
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
      nested: Name__record_plan__38e06ebe44aad386,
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
    {
      kind: 'ConstructField',
      field: User__email__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'ManagerChain' as SelectionName,
        valueIndex: 3,
      },
    ],
    [
      {
        alias: 'email' as SelectionName,
        valueIndex: 4,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2,
      },
    ],
  ],
});
