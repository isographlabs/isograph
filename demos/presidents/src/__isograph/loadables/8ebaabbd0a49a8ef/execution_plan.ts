import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { returnData } from '@isograph/runtime';
import { presidents as Root__presidents__resolver } from '../../../data-layer/fields';
import President__record_plan__f0f133b01e8cad99 from '../../President/record_plans/f0f133b01e8cad99';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__presidents__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__f0f133b01e8cad99,
  },
  {
    kind: 'ConstructOpaqueField',
    field: returnData,
    args: [],
    data: [
      {
        alias: 'presidents' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
