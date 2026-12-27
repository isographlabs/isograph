import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../application/components/Nameplate.tsx';
import { yearsInOffice as Term__yearsInOffice__resolver } from '../../data-layer/fields.ts';
import record_plan__2813e05184d26249 from './2813e05184d26249';
import record_plan__87c93c2a52a1d534 from './87c93c2a52a1d534';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('number'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__2813e05184d26249,
    },
    {
      kind: 'ConstructField',
      field: selectMember('termEnd'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__87c93c2a52a1d534,
    },
    {
      kind: 'ConstructField',
      field: selectMember('end'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('start'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      selfKey: 'number',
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
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Nameplate__resolver,
      selfKey: 'number',
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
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
