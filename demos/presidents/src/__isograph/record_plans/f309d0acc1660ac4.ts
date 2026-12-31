import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import { greeting as SillyPet__greeting__resolver } from '../../application/pages/MountRushmorePage.tsx';
import { shout as SillyPet__shout__resolver } from '../plugins/test/functions/shout_037d7e19d521993b';
import record_plan__16a3cab45349b95b from './16a3cab45349b95b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: SillyPet__greeting__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('mood'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__16a3cab45349b95b,
    },
    {
      kind: 'ConstructField',
      field: selectMember('name'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: SillyPet__shout__resolver,
      selfKey: null,
      args: [
        [
          'voice',
          {
            kind: 'Global',
            name: 'voice',
          },
        ],
      ],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'greeting' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'mood' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'shout' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
