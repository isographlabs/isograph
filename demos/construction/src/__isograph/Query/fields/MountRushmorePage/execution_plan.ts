import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  Header as Query__Header__resolver,
  featuredPresident as Query__featuredPresident__resolver,
} from '../../../../HomePage';
import { MountRushmorePage as Query__MountRushmorePage__resolver } from '../../../../MountRushmorePage';
import President__record_plan__e69da468fbfb87ed from '../../../President/record_plans/e69da468fbfb87ed';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__featuredPresident__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__e69da468fbfb87ed,
  },
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    data: [
      {
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__MountRushmorePage__resolver,
    args: [],
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 1,
      },
    ],
  },
]);
