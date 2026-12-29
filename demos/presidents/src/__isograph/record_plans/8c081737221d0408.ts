import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { presidents as Root__presidents__resolver } from '../../data-layer/fields.ts';
import record_plan__0c660c765a03fea1 from './0c660c765a03fea1';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidents__resolver,
      selfKey: null,
      args: [
        [
          'ids',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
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
      nested: record_plan__0c660c765a03fea1,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'presidents' as SelectionName,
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
