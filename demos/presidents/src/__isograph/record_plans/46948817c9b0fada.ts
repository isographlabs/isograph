import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { TimelineRow as Term__TimelineRow__resolver } from '../../application/components/TimelineRow.tsx';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../data-layer/fields.ts';
import record_plan__9da5da228d444e89 from './9da5da228d444e89';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Term__number__resolver,
      name: 'Term.number',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Term__president__resolver,
      name: 'Term.president',
      args: [],
      data: null,
      nested: record_plan__9da5da228d444e89,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      name: 'Term.yearsInOffice',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Card__resolver,
      name: 'Term.Card',
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__TimelineRow__resolver,
      name: 'Term.TimelineRow',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 2,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'TimelineRow' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'number' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
