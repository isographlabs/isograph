import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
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
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Death__reason__resolver,
      args: [],
      data: null,
      nested: record_plan__682d81294c7b2786,
    },
    {
      kind: 'ConstructField',
      field: Death__successorName__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'date' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'successorName' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
