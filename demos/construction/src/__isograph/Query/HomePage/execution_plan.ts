import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  asString as Name__asString__resolver,
  Header as Query__Header__resolver,
  HomePage as Query__HomePage__resolver,
  user as Query__user__resolver,
  uppercase as String__uppercase__resolver,
  bestFriendId as User__bestFriendId__resolver,
  bestFriend as User__bestFriend__resolver,
  email as User__email__resolver,
  friends as User__friends__resolver,
  name as User__name__resolver,
} from '../../../HomePage';

let executionPlan: ExecutionPlan | null = null;
// on the Query record
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: {
      // on each record that `user` leads to
      steps: [
        {
          kind: 'ConstructField',
          field: User__email__resolver,
          args: [],
          data: null,
          // valueIndex 0. `email` without braces
          selectedWithoutSelectionSet: true,
          nested: null,
        },
        {
          kind: 'ConstructField',
          field: User__name__resolver,
          args: [],
          data: null,
          // valueIndex 1. `name` without braces
          selectedWithoutSelectionSet: true,
          nested: {
            // on each record that `name` leads to
            steps: [
              {
                kind: 'ConstructField',
                field: Name__asString__resolver,
                args: [],
                data: null,
                selectedWithoutSelectionSet: false,
                nested: {
                  // on each record that `asString` leads to
                  steps: [
                    {
                      kind: 'ConstructField',
                      field: String__uppercase__resolver,
                      args: [],
                      data: null,
                      // valueIndex 0. `uppercase` without braces
                      selectedWithoutSelectionSet: true,
                      nested: null,
                    },
                  ],
                  selectionSets: [
                    // valueIndex 0. Braces under `asString`
                    [
                      {
                        alias: 'uppercase' as SelectionName,
                        valueIndex: 0,
                      },
                    ],
                  ],
                },
              },
            ],
            selectionSets: [
              // valueIndex 2. Braces under `name`
              [
                {
                  alias: 'asString' as SelectionName,
                  valueIndex: 0,
                },
              ],
            ],
          },
        },
        {
          kind: 'ConstructField',
          field: User__bestFriendId__resolver,
          args: [],
          data: null,
          // valueIndex 3. `bestFriendId` without braces
          selectedWithoutSelectionSet: true,
          nested: null,
        },
        {
          kind: 'ConstructDisposableField',
          field: User__bestFriend__resolver,
          args: [],
          // bestFriend's braces: { bestFriendId }
          data: [
            {
              alias: 'bestFriendId' as SelectionName,
              valueIndex: 3,
            },
          ],
          selectedWithoutSelectionSet: false,
          nested: {
            // on each record that `bestFriend` leads to
            steps: [
              {
                kind: 'ConstructField',
                field: User__name__resolver,
                args: [],
                data: null,
                // valueIndex 0. `name` without braces
                selectedWithoutSelectionSet: true,
                nested: null,
              },
            ],
            selectionSets: [
              // valueIndex 4. Braces under `bestFriend`
              [
                {
                  alias: 'name' as SelectionName,
                  valueIndex: 0,
                },
              ],
            ],
          },
        },
        {
          kind: 'ConstructDisposableField',
          field: User__friends__resolver,
          args: [],
          data: null,
          selectedWithoutSelectionSet: false,
          nested: {
            // on each record that `friends` leads to
            steps: [
              {
                kind: 'ConstructField',
                field: User__name__resolver,
                args: [],
                data: null,
                // valueIndex 0. `name` without braces
                selectedWithoutSelectionSet: true,
                nested: null,
              },
            ],
            selectionSets: [
              // valueIndex 5. Braces under `friends`
              [
                {
                  alias: 'name' as SelectionName,
                  valueIndex: 0,
                },
              ],
            ],
          },
        },
      ],
      selectionSets: [
        // valueIndex 0. Braces under `user`
        [
          {
            alias: 'email' as SelectionName,
            valueIndex: 0,
          },
          {
            alias: 'name' as SelectionName,
            valueIndex: 2,
          },
        ],
        // valueIndex 1. Braces under `user`
        [
          {
            alias: 'name' as SelectionName,
            valueIndex: 1,
          },
          {
            alias: 'bestFriend' as SelectionName,
            valueIndex: 4,
          },
          {
            alias: 'friends' as SelectionName,
            valueIndex: 5,
          },
        ],
      ],
    },
  },
  // valueIndex 2
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    // Header's braces: { user { email name { asString { uppercase } } } }
    data: [
      {
        alias: 'user' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__HomePage__resolver,
    args: [],
    // HomePage's braces: { Header user { name bestFriend { name } friends { name } } }
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'user' as SelectionName,
        valueIndex: 1,
      },
    ],
  },
]);
