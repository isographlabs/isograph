import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { PresidentsPage as Root__PresidentsPage__resolver } from '../../../../application/pages/PresidentsPage';
import {
  presidentsLink as Root__presidentsLink__resolver,
  presidents as Root__presidents__resolver,
} from '../../../../data-layer/fields';
import President__record_plan__36c2112ad6ff2651 from '../../../President/record_plans/36c2112ad6ff2651';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__presidents__resolver,
    args: [
      {
        kind: 'Literal',
        value: 10,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: true,
    nested: President__record_plan__36c2112ad6ff2651,
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__presidentsLink__resolver,
    args: [
      {
        kind: 'Literal',
        value: 10,
      },
    ],
    data: [
      {
        alias: 'presidents' as SelectionName,
        valueIndex: 0,
      },
    ],
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__36c2112ad6ff2651,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__PresidentsPage__resolver,
    args: [],
    data: [
      {
        alias: 'presidents' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'presidentsLink' as SelectionName,
        valueIndex: 2,
      },
    ],
  },
]);
