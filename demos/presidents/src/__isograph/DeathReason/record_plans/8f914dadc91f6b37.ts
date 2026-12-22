import type { NestedPlan } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import Assassination__record_plan__8a20ecf688a5da68 from '../../Assassination/record_plans/8a20ecf688a5da68';
import Medical__record_plan__bebf0803978b26f0 from '../../Medical/record_plans/bebf0803978b26f0';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Assassination__record_plan__8a20ecf688a5da68,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Medical__record_plan__bebf0803978b26f0,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0,
        payload: 'Selected',
      },
      {
        kind: 'DeathReason.Medical',
        valueIndex: 1,
        payload: 'Selected',
      },
    ]),
  ],
});
