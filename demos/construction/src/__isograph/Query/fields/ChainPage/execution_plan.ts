import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { ChainPage as Query__ChainPage__resolver } from '../../../../ChainPage';
import {
  Header as Query__Header__resolver,
  featuredPresident as Query__featuredPresident__resolver,
} from '../../../../HomePage';
import President__record_plan__35a3b7b7fb718ed7 from '../../../President/record_plans/35a3b7b7fb718ed7';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__featuredPresident__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__35a3b7b7fb718ed7,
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
    field: Query__ChainPage__resolver,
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
