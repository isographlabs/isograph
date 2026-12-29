import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { TimelineRow as Term__TimelineRow__resolver } from '../../application/components/TimelineRow.tsx';
import {
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__43bce64da73df94d from './43bce64da73df94d';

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
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__43bce64da73df94d,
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
      field: Term__Card__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'luckyNumber' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__TimelineRow__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'TimelineRow' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
