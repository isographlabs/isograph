import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../../../application/pages/MountRushmorePage';
import { president as Root__president__resolver } from '../../../../data-layer/fields';
import President__record_plan__423ee615b9c8c836 from '../../../President/record_plans/423ee615b9c8c836';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__president__resolver,
    args: [
      {
        kind: 'Literal',
        value: 3,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__423ee615b9c8c836,
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__president__resolver,
    args: [
      {
        kind: 'Literal',
        value: 16,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__423ee615b9c8c836,
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__president__resolver,
    args: [
      {
        kind: 'Literal',
        value: 26,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__423ee615b9c8c836,
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__president__resolver,
    args: [
      {
        kind: 'Literal',
        value: 1,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__423ee615b9c8c836,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__MountRushmorePage__resolver,
    args: [],
    data: [
      {
        alias: 'jefferson' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'lincoln' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'roosevelt' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'washington' as SelectionName,
        valueIndex: 3,
      },
    ],
  },
]);
