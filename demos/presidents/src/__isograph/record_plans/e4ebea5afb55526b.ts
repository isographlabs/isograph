import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { terms as Root__terms__resolver } from '../../data-layer/fields.ts';
import record_plan__a61dd05e702bebed from './a61dd05e702bebed';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__terms__resolver,
      name: 'Root.terms',
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__a61dd05e702bebed,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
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
