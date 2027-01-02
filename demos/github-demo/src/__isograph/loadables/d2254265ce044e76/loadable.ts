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
  constructOnItems,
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
import { RepositoryPeople as Root__RepositoryPeople__resolver } from '../../../data/githubRepositoryPeople.ts';
import type { Root__RepositoryPeople__output_type } from '../../entities/Root/fields/RepositoryPeople/output_type';
import { PageInfo$endCursor as PageInfo__endCursor__resolver } from '../../plugins/graphql/entities/PageInfo/fields/endCursor';
import { PageInfo$hasNextPage as PageInfo__hasNextPage__resolver } from '../../plugins/graphql/entities/PageInfo/fields/hasNextPage';
import { Repository$assignableUsers as Repository__assignableUsers__resolver } from '../../plugins/graphql/entities/Repository/fields/assignableUsers';
import { Root$repository as Root__repository__resolver } from '../../plugins/graphql/entities/Root/fields/repository';
import { User$login as User__login__resolver } from '../../plugins/graphql/entities/User/fields/login';
import { UserConnection$nodes as UserConnection__nodes__resolver } from '../../plugins/graphql/entities/UserConnection/fields/nodes';
import { UserConnection$pageInfo as UserConnection__pageInfo__resolver } from '../../plugins/graphql/entities/UserConnection/fields/pageInfo';
import { request } from '../../plugins/graphql/requests/Query_e7ce5178035c8b1d';
import type { GraphQLFetch, GraphQLStore, Option } from '../../types';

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
              {
                kind: 'Variable',
                index: 3 as VariableIndex,
              },
              {
                kind: 'Variable',
                index: 2 as VariableIndex,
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
                      kind: 'Object',
                      selections: [
                        {
                          alias: 'Some' as SelectionName,
                          layers: {
                            kind: 'Object',
                            selections: [
                              {
                                alias: 'items' as SelectionName,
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
                                        kind: 'Object',
                                        selections: [
                                          {
                                            alias: 'nodes' as SelectionName,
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
                                                    kind: 'Object',
                                                    selections: [
                                                      {
                                                        alias:
                                                          'Some' as SelectionName,
                                                        layers: {
                                                          kind: 'List',
                                                          payload: {
                                                            kind: 'Object',
                                                            selections: [
                                                              {
                                                                alias:
                                                                  'Some' as SelectionName,
                                                                layers: {
                                                                  kind:
                                                                    'Object',
                                                                  selections: [
                                                                    {
                                                                      alias:
                                                                        'id' as SelectionName,
                                                                      layers:
                                                                        null,
                                                                    },
                                                                    {
                                                                      alias:
                                                                        'login' as SelectionName,
                                                                      layers: {
                                                                        kind:
                                                                          'Removed',
                                                                        unwrapped:
                                                                          0,
                                                                        index:
                                                                          0,
                                                                        payload:
                                                                          {
                                                                            kind:
                                                                              'Removed',
                                                                            unwrapped:
                                                                              0,
                                                                            index:
                                                                              2,
                                                                            payload:
                                                                              {
                                                                                kind:
                                                                                  'Removed',
                                                                                unwrapped:
                                                                                  0,
                                                                                index:
                                                                                  1,
                                                                                payload:
                                                                                  null,
                                                                              },
                                                                          },
                                                                      },
                                                                    },
                                                                  ],
                                                                },
                                                              },
                                                            ],
                                                          },
                                                        },
                                                      },
                                                    ],
                                                  },
                                                },
                                              },
                                            },
                                          },
                                          {
                                            alias: 'pageInfo' as SelectionName,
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
                                                    kind: 'Object',
                                                    selections: [
                                                      {
                                                        alias:
                                                          'endCursor' as SelectionName,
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
                                                        alias:
                                                          'hasNextPage' as SelectionName,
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
                                        ],
                                      },
                                    },
                                  },
                                },
                              },
                            ],
                          },
                        },
                      ],
                    },
                  },
                },
              },
            },
          ],
        },
      }, Root__RepositoryPeople__resolver),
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
        {
          name: 'first' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 2 as VariableIndex,
          },
        },
        {
          name: 'after' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 3 as VariableIndex,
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
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan5,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Repository__assignableUsers__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'after' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 3 as VariableIndex,
          },
        },
        {
          name: 'before' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              },
              {
                name: 'value' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: null,
                },
              },
            ],
          },
        },
        {
          name: 'first' as ArgumentName,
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
                  kind: 'Variable',
                  index: 2 as VariableIndex,
                },
              },
            ],
          },
        },
        {
          name: 'last' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              },
              {
                name: 'value' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: null,
                },
              },
            ],
          },
        },
        {
          name: 'query' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              },
              {
                name: 'value' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: null,
                },
              },
            ],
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
      nested: getRecordPlan6,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'items' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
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
      nested: getRecordPlan8,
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
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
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
      nested: getRecordPlan9,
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
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        UserConnection__nodes__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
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
      nested: getRecordPlan10,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        UserConnection__pageInfo__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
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
      nested: getRecordPlan11,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'nodes' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'pageInfo' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan12,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan11: NestedPlan | null = null;
const getRecordPlan11 = (): NestedPlan => (recordPlan11 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan13,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan12: NestedPlan | null = null;
const getRecordPlan12 = (): NestedPlan => (recordPlan12 ??= {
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
      nested: getRecordPlan14,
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
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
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
      nested: getRecordPlan15,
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
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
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
      nested: getRecordPlan16,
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
let recordPlan15: NestedPlan | null = null;
const getRecordPlan15 = (): NestedPlan => (recordPlan15 ??= {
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
      nested: getRecordPlan17,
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
let recordPlan16: NestedPlan | null = null;
const getRecordPlan16 = (): NestedPlan => (recordPlan16 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan18,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan17: NestedPlan | null = null;
const getRecordPlan17 = (): NestedPlan => (recordPlan17 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        PageInfo__endCursor__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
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
        PageInfo__hasNextPage__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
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
        alias: 'endCursor' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'hasNextPage' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan18: NestedPlan | null = null;
const getRecordPlan18 = (): NestedPlan => (recordPlan18 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnItems,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan19,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan19: NestedPlan | null = null;
const getRecordPlan19 = (): NestedPlan => (recordPlan19 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan20,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan20: NestedPlan | null = null;
const getRecordPlan20 = (): NestedPlan => (recordPlan20 ??= {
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
        User__login__resolver satisfies (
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
        alias: 'login' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
export default (
  globals: {
    readonly graphqlFetch: GraphQLFetch;
    readonly graphqlStore: GraphQLStore;
  },
  ...parameters: readonly [
    owner: string,
    name: string,
    first: number,
    after: Option<string>,
  ]
) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    Root__RepositoryPeople__output_type
  >;
