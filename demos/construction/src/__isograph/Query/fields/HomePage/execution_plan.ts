import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  Header as Query__Header__resolver,
  HomePage as Query__HomePage__resolver,
  featuredPresident as Query__featuredPresident__resolver,
} from '../../../../HomePage';
import President__record_plan__1effb0eaeb4fe834 from '../../../President/record_plans/1effb0eaeb4fe834';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    args: [],
    data: null,
    field: Query__featuredPresident__resolver,
    kind: 'ConstructDisposableField',
    nested: President__record_plan__1effb0eaeb4fe834,
    selectedWithoutSelectionSet: false,
  },
  {
    args: [],
    data: [
      {
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 1,
      },
    ],
    field: Query__Header__resolver,
    kind: 'ConstructDisposableOpaqueField',
  },
  {
    args: [],
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 0,
      },
    ],
    field: Query__HomePage__resolver,
    kind: 'ConstructOpaqueField',
  },
]);
