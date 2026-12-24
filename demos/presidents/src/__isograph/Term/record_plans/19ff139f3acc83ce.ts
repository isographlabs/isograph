import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../../application/components/Nameplate';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  termEnd as Term__termEnd__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import President__record_plan__c40952faabfab2f5 from '../../President/record_plans/c40952faabfab2f5';
import TermEnd__record_plan__49b4339715547ba2 from '../../TermEnd/record_plans/49b4339715547ba2';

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
      nested: President__record_plan__c40952faabfab2f5,
    },
    {
      kind: 'ConstructField',
      name: 'Term.termEnd',
      field: Term__termEnd__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: TermEnd__record_plan__49b4339715547ba2,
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
      name: 'Term.Nameplate',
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
