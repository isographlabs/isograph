import type { NestedPlan, SelectionName } from '@isograph/runtime';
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
      name: 'Resignation.effectiveDate',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Resignation__letterUrl__resolver,
      name: 'Resignation.letterUrl',
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'effectiveDate' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'letterUrl' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
