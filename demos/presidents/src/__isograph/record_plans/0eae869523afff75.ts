import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { Lineage as Term__Lineage__resolver } from '../../application/components/Lineage.tsx';
import {
  predecessor as Term__predecessor__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__711de49424620742 from './711de49424620742';
import record_plan__8530a357f177f821 from './8530a357f177f821';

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
      nested: record_plan__8530a357f177f821,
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
      kind: 'ConstructDisposableField',
      field: Term__predecessor__resolver,
      selfKey: 'id',
      args: [
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
      nested: record_plan__711de49424620742,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Lineage__resolver,
      selfKey: 'id',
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
