import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import {
  constructOnCellValue,
  execute,
  readFields,
  readMatch,
  removeLayers,
  returnData,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { HomePage as Root__HomePage__resolver } from '../../../HomePage.tsx';
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import type { Root__HomePage__output_type } from '../../entities/Root/fields/HomePage/output_type';
import { Pet$age as Pet__age__resolver } from '../../plugins/graphql/entities/Pet/fields/age';
import { Pet$name as Pet__name__resolver } from '../../plugins/graphql/entities/Pet/fields/name';
import { Pet$tagline as Pet__tagline__resolver } from '../../plugins/graphql/entities/Pet/fields/tagline';
import { Root$pet as Root__pet__resolver } from '../../plugins/graphql/entities/Root/fields/pet';
import { request } from '../../plugins/graphql/requests/Query_f96007ba6c936983';
import type { GraphQLFetch, GraphQLStore } from '../../types';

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
                kind: 'Literal',
                value: 'pet-3',
              },
              {
                kind: 'Literal',
                value: 'pet-5',
              },
              {
                kind: 'Literal',
                value: 'pet-1',
              },
              {
                kind: 'Literal',
                value: 'pet-2',
              },
              {
                kind: 'Literal',
                value: 'pet-6',
              },
              {
                kind: 'Literal',
                value: 'pet-4',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-3',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-5',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-1',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-2',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-6',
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
      kind: 'ConstructField',
      field: constructOnCellValue(Root__pet__resolver),
      selfKey: null,
      args: [
        {
          name: 'id' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'pet-4',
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
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'pet' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Unwrapped',
        unwraps: [
          'Cell',
        ],
        payload: {
          kind: 'Object',
          selections: [
            {
              alias: 'henry' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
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
              alias: 'kiki' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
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
              alias: 'makayla' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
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
              alias: 'mimi' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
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
              alias: 'rezor' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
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
              alias: 'tiberius' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'pet' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
                              payload: null,
                            },
                          },
                        },
                      },
                    },
                  ],
                },
              },
            },
          ],
        },
      }, Root__HomePage__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'henry' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'kiki' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
        {
          alias: 'makayla' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
        {
          alias: 'mimi' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'rezor' as SelectionName,
          valueIndex: 11 as ValueIndex,
        },
        {
          alias: 'tiberius' as SelectionName,
          valueIndex: 12 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 13 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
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
      nested: getRecordPlan2,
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
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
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
      nested: getRecordPlan3,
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
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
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
      nested: getRecordPlan4,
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
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue(Pet__age__resolver),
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
      kind: 'ConstructField',
      field: constructOnCellValue(Pet__name__resolver),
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
      field: constructOnCellValue(Pet__tagline__resolver),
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
          'Cell',
          'Result.Ok',
          'Async.Ready',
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
    ]),
  ],
});
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}) =>
  execute(getRecordPlan0(), [], globals, null) as ItemCleanupPair<
    Root__HomePage__output_type
  >;
