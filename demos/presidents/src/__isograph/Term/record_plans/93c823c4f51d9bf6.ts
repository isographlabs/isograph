import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../../application/components/Card';
import { TimelineRow as Term__TimelineRow__resolver } from '../../../application/components/TimelineRow';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import President__record_plan__6e9a451cd0af6f7a from '../../President/record_plans/6e9a451cd0af6f7a';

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
      nested: President__record_plan__6e9a451cd0af6f7a,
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
      kind: 'ConstructOpaqueField',
      name: 'Term.TimelineRow',
      field: Term__TimelineRow__resolver,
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
