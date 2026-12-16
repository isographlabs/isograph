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
    kind: 'ConstructDisposableField',
    field: Query__featuredPresident__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__1effb0eaeb4fe834,
  },
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    data: [
      {
        alias: 'featuredPresident' as SelectionName,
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
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
