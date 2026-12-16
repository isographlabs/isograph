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
    args: [],
    data: null,
    field: Query__featuredPresident__resolver,
    kind: 'ConstructDisposableField',
    nested: President__record_plan__e69da468fbfb87ed,
    selectedWithoutSelectionSet: false,
  },
  {
    args: [],
    data: [
      {
        alias: 'featuredPresident' as SelectionName,
        valueIndex: 0,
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
        valueIndex: 1,
      },
    ],
    field: Query__MountRushmorePage__resolver,
    kind: 'ConstructOpaqueField',
  },
]);
