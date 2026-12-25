import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import {
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__bea0f2eb3f29eba2 from './bea0f2eb3f29eba2';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      name: 'every_type.luckyNumber',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('number'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__bea0f2eb3f29eba2,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      name: 'Term.yearsInOffice',
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Card__resolver,
      name: 'Term.Card',
      selfKey: null,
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
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Card' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'number' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
