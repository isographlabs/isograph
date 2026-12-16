import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  bestFriendId as User__bestFriendId__resolver,
  bestFriend as User__bestFriend__resolver,
  email as User__email__resolver,
  name as User__name__resolver,
} from '../../../HomePage';
import User__record_plan__a45218fe3a513961 from './a45218fe3a513961';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: User__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: User__email__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: User__bestFriendId__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: User__bestFriend__resolver,
      args: [],
      data: [
        {
          alias: 'bestFriendId' as SelectionName,
          valueIndex: 2,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: User__record_plan__a45218fe3a513961,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'name' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'email' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'bestFriend' as SelectionName,
        valueIndex: 3,
      },
    ],
  ],
});
