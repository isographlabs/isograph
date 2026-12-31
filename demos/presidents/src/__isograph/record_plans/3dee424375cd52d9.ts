import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { VicePresident$homeState as VicePresident__homeState__resolver } from '../plugins/graphql/VicePresident$fields';
import { request } from '../plugins/graphql/requests/VicePresident_90a2a4aa2d6fa90a';
import { log } from '../plugins/test/functions/log_6a13bf395934c728';

let recordPlan0: NestedPlan | null = null;
const getRecordPlan0 = (): NestedPlan => (recordPlan0 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: request,
      selfKey: null,
      args: [
        [
          'variables',
          {
            kind: 'List',
            value: [],
          },
        ],
        [
          'graphqlFetch',
          {
            kind: 'Global',
            name: 'graphqlFetch',
          },
        ],
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'fn',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__homeState__resolver,
      selfKey: 'id',
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'homeState' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'the last step of fn',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: (input: {
        readonly data: ReadonlyCell<{
          readonly value: unknown;
        }>;
      }) => input.data.getUnsafe().value,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'value' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
    ]),
  ],
});
export default getRecordPlan0;
