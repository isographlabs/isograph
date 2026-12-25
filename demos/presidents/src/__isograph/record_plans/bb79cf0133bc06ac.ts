import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { assassin as Assassination__assassin__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Assassination__assassin__resolver,
      name: 'Assassination.assassin',
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'assassin' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
