import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__6630d6d8e9e6e804 from './6630d6d8e9e6e804';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: Term__number__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Term__president__resolver,
      args: [],
      data: null,
      nested: record_plan__6630d6d8e9e6e804,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Card__resolver,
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
