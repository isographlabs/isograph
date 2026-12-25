import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import record_plan__b98a459fdf7d97b8 from './b98a459fdf7d97b8';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
        {
          kind: 'Variable',
          index: 1 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__b98a459fdf7d97b8,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
