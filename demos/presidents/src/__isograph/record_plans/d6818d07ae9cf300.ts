import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import { fetchPresident as PresidentRef__fetch__resolver } from '../../data-layer/fields.ts';
import record_plan__32a834d605229be1 from './32a834d605229be1';
import record_plan__aaf612c2a95f7d2d from './aaf612c2a95f7d2d';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__aaf612c2a95f7d2d,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: PresidentRef__fetch__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
      nested: record_plan__32a834d605229be1,
      additions: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
