import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { node as Edge__node__resolver } from '../../data-layer/connection.ts';
import record_plan__46948817c9b0fada from './46948817c9b0fada';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Edge__node__resolver,
      args: [],
      data: null,
      nested: record_plan__46948817c9b0fada,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
