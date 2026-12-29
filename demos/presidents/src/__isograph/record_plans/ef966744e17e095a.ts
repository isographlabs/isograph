import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import record_plan__e6389d1de7437b16 from './e6389d1de7437b16';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      selfKey: null,
      args: [
        [
          'first',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'after',
          {
            kind: 'Variable',
            index: 1 as VariableIndex,
          },
        ],
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
      nested: record_plan__e6389d1de7437b16,
      additions: [],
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
