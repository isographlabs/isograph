import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import { equalOption } from '../equal';
import record_plan__7ce88e317bc7aa21 from './7ce88e317bc7aa21';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      identity: {
        name: 'Root.presidentsConnection',
        equal: [
          Object.is,
          equalOption(Object.is),
          Object.is,
        ],
      },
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
        {
          kind: 'Variable',
          index: 2 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__7ce88e317bc7aa21,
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
