import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../application/components/Nameplate.tsx';
import { yearsInOffice as Term__yearsInOffice__resolver } from '../../data-layer/fields.ts';
import record_plan__d6818d07ae9cf300 from './d6818d07ae9cf300';
import record_plan__d7503e7f4d6be030 from './d7503e7f4d6be030';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__d6818d07ae9cf300,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('termEnd'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__d7503e7f4d6be030,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('end'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('start'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'end' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'start' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Nameplate__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'termEnd' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
