import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { Lineage as Term__Lineage__resolver } from '../../application/components/Lineage.tsx';
import {
  predecessor as Term__predecessor__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__2237a77db7bc7420 from './2237a77db7bc7420';
import record_plan__711de49424620742 from './711de49424620742';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      identity: null,
      selfKey: null,
      args: [],
      data: null,
    },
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
      nested: record_plan__2237a77db7bc7420,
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
      field: Term__Card__resolver,
      identity: {
        name: 'Term.Card',
        equal: [],
      },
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
      identity: {
        name: 'Term.predecessor',
        equal: [],
      },
      selfKey: 'number',
      args: [],
      data: null,
      nested: record_plan__711de49424620742,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Lineage__resolver,
      identity: {
        name: 'Term.Lineage',
        equal: [],
      },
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
