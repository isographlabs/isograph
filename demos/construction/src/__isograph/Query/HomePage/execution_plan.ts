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
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: {
      steps: [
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
          nested: {
            steps: [
              {
                kind: 'ConstructField',
                field: Name__asString__resolver,
                args: [],
                data: null,
                selectedWithoutSelectionSet: false,
                nested: {
                  steps: [
                    {
                      kind: 'ConstructField',
                      field: String__uppercase__resolver,
                      args: [],
                      data: null,
                      selectedWithoutSelectionSet: true,
                      nested: null,
                    },
                  ],
                  selectionSets: [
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
              valueIndex: 3,
            },
          ],
          selectedWithoutSelectionSet: false,
          nested: {
            steps: [
              {
                kind: 'ConstructField',
                field: User__name__resolver,
                args: [],
                data: null,
                selectedWithoutSelectionSet: true,
                nested: null,
              },
            ],
            selectionSets: [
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
            steps: [
              {
                kind: 'ConstructField',
                field: User__name__resolver,
                args: [],
                data: null,
                selectedWithoutSelectionSet: true,
                nested: null,
              },
            ],
            selectionSets: [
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
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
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
