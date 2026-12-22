import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../../application/components/Nameplate';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  termEnd as Term__termEnd__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import President__record_plan__859a82e62f81a12f from '../../President/record_plans/859a82e62f81a12f';
import TermEnd__record_plan__a15e0223148db631 from '../../TermEnd/record_plans/a15e0223148db631';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Term__number__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: Term__president__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__859a82e62f81a12f,
    },
    {
      kind: 'ConstructField',
      field: Term__termEnd__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: TermEnd__record_plan__a15e0223148db631,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Term__Nameplate__resolver,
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
          alias: 'termEnd' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 4,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
