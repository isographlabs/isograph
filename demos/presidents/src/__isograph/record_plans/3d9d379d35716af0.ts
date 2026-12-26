import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { Nameplate as Term__Nameplate__resolver } from '../../application/components/Nameplate.tsx';
import {
  number as Term__number__resolver,
  president as Term__president__resolver,
  termEnd as Term__termEnd__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
} from '../../data-layer/fields.ts';
import record_plan__9a7a49af237d044f from './9a7a49af237d044f';
import record_plan__dcb9882f43529122 from './dcb9882f43529122';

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
      nested: record_plan__dcb9882f43529122,
    },
    {
      kind: 'ConstructField',
      field: Term__termEnd__resolver,
      args: [],
      data: null,
      nested: record_plan__9a7a49af237d044f,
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
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'termEnd' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'president' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
