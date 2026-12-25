import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../application/components/Card.tsx';
import { Lineage as Term__Lineage__resolver } from '../../application/components/Lineage.tsx';
import {
  number as Term__number__resolver,
  predecessor as Term__predecessor__resolver,
  president as Term__president__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../data-layer/fields.ts';
import record_plan__4026442812d65e54 from './4026442812d65e54';
import record_plan__55efc0dfd24ed340 from './55efc0dfd24ed340';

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
      nested: record_plan__55efc0dfd24ed340,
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
      kind: 'ConstructDisposableField',
      field: Term__predecessor__resolver,
      name: 'Term.predecessor',
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 0,
        },
      ],
      nested: record_plan__4026442812d65e54,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Lineage__resolver,
      name: 'Term.Lineage',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 5,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
