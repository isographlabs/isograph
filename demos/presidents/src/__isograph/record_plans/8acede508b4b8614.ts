import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import {
  date as Death__date__resolver,
  reason as Death__reason__resolver,
  successorName as Death__successorName__resolver,
} from '../../data-layer/fields.ts';
import record_plan__682d81294c7b2786 from './682d81294c7b2786';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Death__date__resolver,
      name: 'Death.date',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Death__reason__resolver,
      name: 'Death.reason',
      args: [],
      data: null,
      nested: record_plan__682d81294c7b2786,
    },
    {
      kind: 'ConstructField',
      field: Death__successorName__resolver,
      name: 'Death.successorName',
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'date' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'successorName' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
