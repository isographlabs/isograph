import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { Lineage as Term__Lineage__resolver } from '../../application/components/Lineage.tsx';
import {
  predecessor as Term__predecessor__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import record_plan__4026442812d65e54 from './4026442812d65e54';
import record_plan__97a8a6eeab781080 from './97a8a6eeab781080';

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
      nested: record_plan__97a8a6eeab781080,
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
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: Term__predecessor__resolver,
      name: 'Term.predecessor',
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
      nested: record_plan__4026442812d65e54,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Lineage__resolver,
      name: 'Term.Lineage',
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
