import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  Header as Query__Header__resolver,
  featuredPresident as Query__featuredPresident__resolver,
} from '../../../../HomePage';
import { ProfilePage as Query__ProfilePage__resolver } from '../../../../ProfilePage';
import President__record_plan__41cbead8c5463c49 from '../../../President/record_plans/41cbead8c5463c49';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    args: [],
    data: null,
    field: Query__featuredPresident__resolver,
    kind: 'ConstructDisposableField',
    nested: President__record_plan__41cbead8c5463c49,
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
    field: Query__ProfilePage__resolver,
    kind: 'ConstructOpaqueField',
  },
]);
