import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { Lineage as Term__Lineage__resolver } from '../../application/components/Lineage.tsx';
import {
  predecessor as Term__predecessor__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__0ccb0a6120b753e8 from './0ccb0a6120b753e8';
import record_plan__8d0c773c32996e4d from './8d0c773c32996e4d';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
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
      nested: record_plan__8d0c773c32996e4d,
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
      field: Term__Card__resolver,
      selfKey: 'number',
      args: [],
      data: [
        {
          alias: 'luckyNumber' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'number' as SelectionName,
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
      kind: 'ConstructDisposableField',
      field: Term__predecessor__resolver,
      selfKey: 'number',
      args: [],
      data: null,
      nested: record_plan__0ccb0a6120b753e8,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Lineage__resolver,
      selfKey: 'number',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 9 as ValueIndex,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
