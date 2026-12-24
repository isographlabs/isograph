import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../../application/pages/MountRushmorePage';
import { term as Root__term__resolver } from '../../../data-layer/fields';
import Option__record_plan__b5215b85a494aa70 from '../../Option/record_plans/b5215b85a494aa70';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    name: 'Root.term',
    field: Root__term__resolver,
    args: [
      {
        kind: 'Literal',
        value: 3,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__b5215b85a494aa70,
  },
  {
    kind: 'ConstructDisposableField',
    name: 'Root.term',
    field: Root__term__resolver,
    args: [
      {
        kind: 'Literal',
        value: 16,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__b5215b85a494aa70,
  },
  {
    kind: 'ConstructDisposableField',
    name: 'Root.term',
    field: Root__term__resolver,
    args: [
      {
        kind: 'Literal',
        value: 26,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__b5215b85a494aa70,
  },
  {
    kind: 'ConstructDisposableField',
    name: 'Root.term',
    field: Root__term__resolver,
    args: [
      {
        kind: 'Literal',
        value: 1,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__b5215b85a494aa70,
  },
  {
    kind: 'ConstructOpaqueField',
    name: 'Root.MountRushmorePage',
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
