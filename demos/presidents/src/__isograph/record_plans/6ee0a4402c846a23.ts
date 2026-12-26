import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import {
  effectiveDate as Resignation__effectiveDate__resolver,
  letterUrl as Resignation__letterUrl__resolver,
} from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Resignation__effectiveDate__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Resignation__letterUrl__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'effectiveDate' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'letterUrl' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
