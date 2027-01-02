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
  returnData,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import { PetDetails as Pet__PetDetails__resolver } from '../../../PetDetails.tsx';
import { PetPage as Root__PetPage__resolver } from '../../../PetPage.tsx';
import { root as Pet__root__resolver } from '../../../petRoot.ts';
import type { Root__PetPage__output_type } from '../../entities/Root/fields/PetPage/output_type';
import { Pet$age as Pet__age__resolver } from '../../plugins/graphql/entities/Pet/fields/age';
import { Pet$checkIns as Pet__checkIns__resolver } from '../../plugins/graphql/entities/Pet/fields/checkIns';
import { Pet$favoritePhrase as Pet__favoritePhrase__resolver } from '../../plugins/graphql/entities/Pet/fields/favoritePhrase';
import { Pet$name as Pet__name__resolver } from '../../plugins/graphql/entities/Pet/fields/name';
import { Pet$nicknames as Pet__nicknames__resolver } from '../../plugins/graphql/entities/Pet/fields/nicknames';
import { Pet$owners as Pet__owners__resolver } from '../../plugins/graphql/entities/Pet/fields/owners';
import { Pet$potentialBestFriends as Pet__potentialBestFriends__resolver } from '../../plugins/graphql/entities/Pet/fields/potentialBestFriends';
import { Pet$stats as Pet__stats__resolver } from '../../plugins/graphql/entities/Pet/fields/stats';
import { Pet$tagline as Pet__tagline__resolver } from '../../plugins/graphql/entities/Pet/fields/tagline';
import { PetStats$cuteness as PetStats__cuteness__resolver } from '../../plugins/graphql/entities/PetStats/fields/cuteness';
import { Root$pet as Root__pet__resolver } from '../../plugins/graphql/entities/Root/fields/pet';
import { Root$viewer as Root__viewer__resolver } from '../../plugins/graphql/entities/Root/fields/viewer';
import { request as $request } from '../../plugins/graphql/requests/Pet_10cb59ffa563ea75';
import { request } from '../../plugins/graphql/requests/Query_1a821cf69f2f05bd';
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
        Root__pet__resolver satisfies (input: never) => Type0__ItemCleanupPair,
      ),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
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
              alias: 'pet' as SelectionName,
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
                      payload: null,
                    },
                  },
                },
              },
            },
          ],
        },
      }, Root__PetPage__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
      ],
      data: [
        {
          alias: 'pet' as SelectionName,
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
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Pet__age__resolver satisfies (input: never) => Type0__ItemCleanupPair,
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
        Pet__name__resolver satisfies (input: never) => Type0__ItemCleanupPair,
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
        Pet__tagline__resolver satisfies (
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
              alias: 'age' as SelectionName,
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
              alias: 'id' as SelectionName,
              layers: null,
            },
            {
              alias: 'name' as SelectionName,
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
              alias: 'tagline' as SelectionName,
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
      }, Pet__PetCard__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'age' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'id' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'tagline' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'Loadable',
      plan: getRecordPlan6,
      capturedVariables: [],
      capturedValues: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'loadDetails' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: $request,
      selfKey: null,
      args: [
        {
          name: 'variables' as ArgumentName,
          value: {
            kind: 'List',
            value: [],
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
        Pet__checkIns__resolver satisfies (
          input: never,
        ) => Type0__ItemCleanupPair,
      ),
      selfKey: 'id',
      args: [
        {
          name: 'limit' as ArgumentName,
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
          name: 'skip' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 0,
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
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Pet__favoritePhrase__resolver satisfies (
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
        Pet__nicknames__resolver satisfies (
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
        Pet__potentialBestFriends__resolver satisfies (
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
      nested: getRecordPlan7,
    },
    {
      kind: 'ConstructField',
      field: Pet__root__resolver,
      selfKey: 'id',
      args: [],
      data: null,
      nested: getRecordPlan8,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Pet__stats__resolver satisfies (input: never) => Type0__ItemCleanupPair,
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
      nested: getRecordPlan9,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Pet__owners__resolver satisfies (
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
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'favoritePhrase' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'nicknames' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'potentialBestFriends' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'root' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'stats' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Object',
        selections: [
          {
            alias: 'checkIns' as SelectionName,
            layers: null,
          },
          {
            alias: 'details' as SelectionName,
            layers: {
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
                    alias: 'favoritePhrase' as SelectionName,
                    layers: {
                      kind: 'Removed',
                      unwrapped: 0,
                      index: 0,
                      payload: {
                        kind: 'Variants',
                        arms: [
                          {
                            kind: 'Async.Ready',
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 1,
                              payload: null,
                            },
                          },
                        ],
                      },
                    },
                  },
                  {
                    alias: 'nicknames' as SelectionName,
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
                    alias: 'potentialBestFriends' as SelectionName,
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
                    alias: 'root' as SelectionName,
                    layers: {
                      kind: 'Object',
                      selections: [
                        {
                          alias: 'viewer' as SelectionName,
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
                  {
                    alias: 'stats' as SelectionName,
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
                            kind: 'Variants',
                            arms: [
                              {
                                kind: 'Option.Some',
                                payload: {
                                  kind: 'Object',
                                  selections: [
                                    {
                                      alias: 'cuteness' as SelectionName,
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
          {
            alias: 'owners' as SelectionName,
            layers: null,
          },
        ],
      }, Pet__PetDetails__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'checkIns' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'details' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
        {
          alias: 'owners' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 9 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan10,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Root__viewer__resolver satisfies (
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
        alias: 'viewer' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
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
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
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
      nested: getRecordPlan13,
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
let recordPlan11: NestedPlan | null = null;
const getRecordPlan11 = (): NestedPlan => (recordPlan11 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan14,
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
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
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
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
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
      nested: getRecordPlan17,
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
      nested: getRecordPlan18,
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
let recordPlan17: NestedPlan | null = null;
const getRecordPlan17 = (): NestedPlan => (recordPlan17 ??= {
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
      nested: getRecordPlan20,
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
let recordPlan18: NestedPlan | null = null;
const getRecordPlan18 = (): NestedPlan => (recordPlan18 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.None'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan21,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan22,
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
let recordPlan19: NestedPlan | null = null;
const getRecordPlan19 = (): NestedPlan => (recordPlan19 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        Pet__age__resolver satisfies (input: never) => Type0__ItemCleanupPair,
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
        Pet__name__resolver satisfies (input: never) => Type0__ItemCleanupPair,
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
        Pet__tagline__resolver satisfies (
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
              alias: 'age' as SelectionName,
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
              alias: 'id' as SelectionName,
              layers: null,
            },
            {
              alias: 'name' as SelectionName,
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
              alias: 'tagline' as SelectionName,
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
      }, Pet__PetCard__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'age' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'id' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'tagline' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
        valueIndex: 1 as ValueIndex,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan21: NestedPlan | null = null;
const getRecordPlan21 = (): NestedPlan => (recordPlan21 ??= {
  steps: [],
  selectionSets: [
    readFields([]),
  ],
});
let recordPlan22: NestedPlan | null = null;
const getRecordPlan22 = (): NestedPlan => (recordPlan22 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnValueDisposable(
        PetStats__cuteness__resolver satisfies (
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
        alias: 'cuteness' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [id: string]) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    Root__PetPage__output_type
  >;
