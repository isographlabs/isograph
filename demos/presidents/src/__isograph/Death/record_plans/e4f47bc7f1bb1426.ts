import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  date as Death__date__resolver,
  reason as Death__reason__resolver,
  successorName as Death__successorName__resolver,
} from '../../../data-layer/fields';
import DeathReason__record_plan__8f914dadc91f6b37 from '../../DeathReason/record_plans/8f914dadc91f6b37';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Death.date',
      field: Death__date__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'Death.reason',
      field: Death__reason__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: DeathReason__record_plan__8f914dadc91f6b37,
    },
    {
      kind: 'ConstructField',
      name: 'Death.successorName',
      field: Death__successorName__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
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
