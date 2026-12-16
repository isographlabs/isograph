import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  Header as Query__Header__resolver,
  user as Query__user__resolver,
} from '../../../../HomePage';
import { ProfilePage as Query__ProfilePage__resolver } from '../../../../ProfilePage';
import User__record_plan__0b4eee6a8edb47fe from '../../../User/record_plans/0b4eee6a8edb47fe';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: User__record_plan__0b4eee6a8edb47fe,
  },
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    data: [
      {
        alias: 'user' as SelectionName,
        valueIndex: 1,
      },
    ],
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__ProfilePage__resolver,
    args: [],
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'user' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
