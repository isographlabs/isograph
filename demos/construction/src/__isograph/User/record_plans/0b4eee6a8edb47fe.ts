import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  bestFriendId as User__bestFriendId__resolver,
  bestFriend as User__bestFriend__resolver,
  email as User__email__resolver,
  name as User__name__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
import User__record_plan__c6b7e37ca88f375a from './c6b7e37ca88f375a';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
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
          valueIndex: 0,
        },
      ],
      selectedWithoutSelectionSet: true,
      nested: User__record_plan__c6b7e37ca88f375a,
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
      field: User__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: Name__record_plan__38e06ebe44aad386,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'bestFriend' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'email' as SelectionName,
        valueIndex: 3,
      },
      {
        alias: 'fullName' as SelectionName,
        valueIndex: 4,
      },
      {
        alias: 'hasBestFriend' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'shouted' as SelectionName,
        valueIndex: 5,
      },
    ],
    [
      {
        alias: 'email' as SelectionName,
        valueIndex: 3,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 5,
      },
    ],
  ],
});
