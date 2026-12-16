import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  Header as Query__Header__resolver,
  HomePage as Query__HomePage__resolver,
  user as Query__user__resolver,
} from '../../../../HomePage';
import User__record_plan__88dce0d1e0d7ad61 from '../../../User/record_plans/88dce0d1e0d7ad61';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: User__record_plan__88dce0d1e0d7ad61,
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
    field: Query__HomePage__resolver,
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
