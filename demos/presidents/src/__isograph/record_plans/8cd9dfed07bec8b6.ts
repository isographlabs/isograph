import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../application/components/Nameplate.tsx';
import { yearsInOffice as Term__yearsInOffice__resolver } from '../../data-layer/fields.ts';
import record_plan__32a834d605229be1 from './32a834d605229be1';
import record_plan__d7503e7f4d6be030 from './d7503e7f4d6be030';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('number'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__32a834d605229be1,
    },
    {
      kind: 'ConstructField',
      field: selectMember('termEnd'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__d7503e7f4d6be030,
    },
    {
      kind: 'ConstructField',
      field: selectMember('end'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('start'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      identity: {
        name: 'Term.yearsInOffice',
        equal: [],
      },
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
      identity: {
        name: 'Term.Nameplate',
        equal: [],
      },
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
