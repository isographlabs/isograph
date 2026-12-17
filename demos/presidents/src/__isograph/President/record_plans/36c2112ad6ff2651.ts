import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { Nameplate as President__Nameplate__resolver } from '../../../application/components/Nameplate';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Name__record_plan__38e06ebe44aad386,
    },
    {
      kind: 'ConstructField',
      field: President__number__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Nameplate__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 4,
      },
    ],
  ],
});
