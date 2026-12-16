import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { FriendsPage as Query__FriendsPage__resolver } from '../../../../FriendsPage';
import {
  Header as Query__Header__resolver,
  user as Query__user__resolver,
} from '../../../../HomePage';
import User__record_plan__811de25d374d49e8 from '../../../User/record_plans/811de25d374d49e8';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: User__record_plan__811de25d374d49e8,
  },
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    data: [
      {
        alias: 'user' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__FriendsPage__resolver,
    args: [],
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'user' as SelectionName,
        valueIndex: 1,
      },
    ],
  },
]);
