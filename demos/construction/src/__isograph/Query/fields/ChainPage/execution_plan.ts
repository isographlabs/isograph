import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { ChainPage as Query__ChainPage__resolver } from '../../../../ChainPage';
import {
  Header as Query__Header__resolver,
  user as Query__user__resolver,
} from '../../../../HomePage';
import User__record_plan__5ede7764fc9bf6db from '../../../User/record_plans/5ede7764fc9bf6db';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: User__record_plan__5ede7764fc9bf6db,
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
    field: Query__ChainPage__resolver,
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
