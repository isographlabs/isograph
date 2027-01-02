import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import {
  cellFunctions,
  constructOnCellValue,
  constructOnValueDisposable,
  enumFunctions,
  execute,
  readFields,
  readMatch,
  readValue,
  removeLayers,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import {
  RepositoryDescription as Repository__RepositoryDescription__resolver,
  RepositoryOverview as Root__RepositoryOverview__resolver,
} from '../../../data/githubRepository.ts';
import type { Root__RepositoryOverview__output_type } from '../../entities/Root/fields/RepositoryOverview/output_type';
import { Repository$description as Repository__description__resolver } from '../../plugins/graphql/entities/Repository/fields/description';
import { Repository$isPrivate as Repository__isPrivate__resolver } from '../../plugins/graphql/entities/Repository/fields/isPrivate';
import { Repository$nameWithOwner as Repository__nameWithOwner__resolver } from '../../plugins/graphql/entities/Repository/fields/nameWithOwner';
import { Repository$stargazerCount as Repository__stargazerCount__resolver } from '../../plugins/graphql/entities/Repository/fields/stargazerCount';
import { Root$repository as Root__repository__resolver } from '../../plugins/graphql/entities/Root/fields/repository';
import { request } from '../../plugins/graphql/requests/Query_1095b5ed931747e8';
import type { GraphQLFetch, GraphQLStore } from '../../types';

type Type0__ItemCleanupPair = ItemCleanupPair<ReadonlyCell<unknown>>;
let recordPlan0: NestedPlan | null = null;
const getRecordPlan0 = (): NestedPlan => (recordPlan0 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: request,
      selfKey: null,
      args: [
        {
          name: 'variables' as ArgumentName,
          value: {
            kind: 'List',
            value: [
              {
                kind: 'Variable',
                index: 1 as VariableIndex,
              },
              {
                kind: 'Variable',
                index: 0 as VariableIndex,
              },
            ],
          },
        },
        {
          name: 'graphqlFetch' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlFetch',
          },
        },
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Root__repository__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
      args: [
        {
          name: 'followRenames' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Option.Some',
                },
              },
              {
                name: 'value' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: true,
                },
              },
            ],
          },
        },
        {
          name: 'name' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 1 as VariableIndex,
          },
        },
        {
          name: 'owner' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Unwrapped',
        unwraps: [
          cellFunctions,
          enumFunctions('Result.Ok'),
          enumFunctions('Async.Ready', 'Async.Pending'),
          enumFunctions('Option.Some'),
        ],
        payload: {
          kind: 'Object',
          selections: [
            {
              alias: 'repository' as SelectionName,
              layers: {
                kind: 'Removed',
                unwrapped: 0,
                index: 0,
                payload: {
                  kind: 'Removed',
                  unwrapped: 0,
                  index: 2,
                  payload: {
                    kind: 'Removed',
                    unwrapped: 0,
                    index: 1,
                    payload: {
                      kind: 'Removed',
                      unwrapped: 0,
                      index: 3,
                      payload: {
                        kind: 'Object',
                        selections: [
                          {
                            alias: 'id' as SelectionName,
                            layers: null,
                          },
                          {
                            alias: 'isPrivate' as SelectionName,
                            layers: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 0,
                              payload: {
                                kind: 'Removed',
                                unwrapped: 0,
                                index: 2,
                                payload: {
                                  kind: 'Removed',
                                  unwrapped: 0,
                                  index: 1,
                                  payload: null,
                                },
                              },
                            },
                          },
                          {
                            alias: 'nameWithOwner' as SelectionName,
                            layers: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 0,
                              payload: {
                                kind: 'Removed',
                                unwrapped: 0,
                                index: 2,
                                payload: {
                                  kind: 'Removed',
                                  unwrapped: 0,
                                  index: 1,
                                  payload: null,
                                },
                              },
                            },
                          },
                          {
                            alias: 'repositoryDescription' as SelectionName,
                            layers: null,
                          },
                          {
                            alias: 'stargazerCount' as SelectionName,
                            layers: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 0,
                              payload: {
                                kind: 'Removed',
                                unwrapped: 0,
                                index: 2,
                                payload: {
                                  kind: 'Removed',
                                  unwrapped: 0,
                                  index: 1,
                                  payload: null,
                                },
                              },
                            },
                          },
                        ],
                      },
                    },
                  },
                },
              },
            },
          ],
        },
      }, Root__RepositoryOverview__resolver),
      selfKey: null,
      args: [
        {
          name: 'owner' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'name' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 1 as VariableIndex,
          },
        },
      ],
      data: [
        {
          alias: 'repository' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan2,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan3,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Err'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Ok'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan4,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Result.Err',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Result.Ok',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.None'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan5,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Option.None',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Option.Some',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Repository__isPrivate__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Repository__nameWithOwner__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Repository__description__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Unwrapped',
        unwraps: [
          cellFunctions,
          enumFunctions('Result.Ok'),
          enumFunctions('Async.Ready', 'Async.Pending'),
        ],
        payload: {
          kind: 'Object',
          selections: [
            {
              alias: 'description' as SelectionName,
              layers: {
                kind: 'Removed',
                unwrapped: 0,
                index: 0,
                payload: {
                  kind: 'Removed',
                  unwrapped: 0,
                  index: 2,
                  payload: {
                    kind: 'Removed',
                    unwrapped: 0,
                    index: 1,
                    payload: null,
                  },
                },
              },
            },
          ],
        },
      }, Repository__RepositoryDescription__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'description' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Repository__stargazerCount__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'graphqlStore' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'graphqlStore',
          },
        },
      ],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'isPrivate' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'nameWithOwner' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'repositoryDescription' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'stargazerCount' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [owner: string, name: string]) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    Root__RepositoryOverview__output_type
  >;
