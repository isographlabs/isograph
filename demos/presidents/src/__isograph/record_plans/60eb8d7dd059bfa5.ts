import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__1c6b2d37d8179982 from './1c6b2d37d8179982';
import record_plan__58eff16b8821df4e from './58eff16b8821df4e';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__58eff16b8821df4e,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__1c6b2d37d8179982,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'DeathReason.Medical',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
