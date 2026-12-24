import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  effectiveDate as Resignation__effectiveDate__resolver,
  letterUrl as Resignation__letterUrl__resolver,
} from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Resignation.effectiveDate',
      field: Resignation__effectiveDate__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'Resignation.letterUrl',
      field: Resignation__letterUrl__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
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
