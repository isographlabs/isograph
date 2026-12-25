import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../application/components/Nameplate.tsx';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  termEnd as Term__termEnd__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../data-layer/fields.ts';
import record_plan__49b4339715547ba2 from './49b4339715547ba2';
import record_plan__c40952faabfab2f5 from './c40952faabfab2f5';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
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
      nested: record_plan__c40952faabfab2f5,
    },
    {
      kind: 'ConstructField',
      field: Term__termEnd__resolver,
      args: [],
      data: null,
      nested: record_plan__49b4339715547ba2,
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
