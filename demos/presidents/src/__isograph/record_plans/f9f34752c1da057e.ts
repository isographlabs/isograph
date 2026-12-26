import type {
  Equal,
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import {
  PresidentIds as PresidentIds__entity,
  terms as Root__terms__resolver,
} from '../../data-layer/fields.ts';
import type { PresidentIds } from '../types';
import record_plan__585b7f32737dc8b7 from './585b7f32737dc8b7';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__terms__resolver,
      identity: {
        name: 'Root.terms',
        equal: [
          PresidentIds__entity as unknown as Equal<PresidentIds>,
        ],
      },
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__585b7f32737dc8b7,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      identity: null,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'terms' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
