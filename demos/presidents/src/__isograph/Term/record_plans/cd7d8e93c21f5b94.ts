import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../../application/components/Card';
import { Lineage as Term__Lineage__resolver } from '../../../application/components/Lineage';
import {
  number as Term__number__resolver,
  predecessor as Term__predecessor__resolver,
  president as Term__president__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import Option__record_plan__5b2eea2784709d22 from '../../Option/record_plans/5b2eea2784709d22';
import President__record_plan__8b36a7b812df1684 from '../../President/record_plans/8b36a7b812df1684';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Term.number',
      field: Term__number__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'Term.president',
      field: Term__president__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__8b36a7b812df1684,
    },
    {
      kind: 'ConstructField',
      name: 'Term.yearsInOffice',
      field: Term__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'Term.Card',
      field: Term__Card__resolver,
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
      name: 'Term.predecessor',
      field: Term__predecessor__resolver,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 0,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: Option__record_plan__5b2eea2784709d22,
    },
    {
      kind: 'ConstructOpaqueField',
      name: 'Term.Lineage',
      field: Term__Lineage__resolver,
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
