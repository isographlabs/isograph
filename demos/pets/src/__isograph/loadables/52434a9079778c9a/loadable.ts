import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  execute,
  readFields,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { HomePage as Root__HomePage__resolver } from '../../../HomePage.tsx';
import { NewsfeedDetails as NewsfeedItem__NewsfeedDetails__resolver } from '../../../NewsfeedDetails.tsx';
import { NewsfeedEntry as NewsfeedEdge__NewsfeedEntry__resolver } from '../../../NewsfeedEntry.tsx';
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import { PetOfEdge as PetEdge__PetOfEdge__resolver } from '../../../PetOfEdge.tsx';
import { favoritePet as Root__favoritePet__resolver } from '../../../favoritePet.ts';
import type { Root__HomePage__output_type } from '../../entities/Root/fields/HomePage/output_type';
import {
  Advertisement$advertiser as Advertisement__advertiser__resolver,
  Advertisement$message as Advertisement__message__resolver,
} from '../../plugins/graphql/Advertisement$fields';
import {
  BlogPost$content as BlogPost__content__resolver,
  BlogPost$title as BlogPost__title__resolver,
} from '../../plugins/graphql/BlogPost$fields';
import {
  CheckIn$location as CheckIn__location__resolver,
  CheckIn$time as CheckIn__time__resolver,
} from '../../plugins/graphql/CheckIn$fields';
import { NewsfeedConnection$edges as NewsfeedConnection__edges__resolver } from '../../plugins/graphql/NewsfeedConnection$fields';
import { NewsfeedEdge$node as NewsfeedEdge__node__resolver } from '../../plugins/graphql/NewsfeedEdge$fields';
import { Person$pets as Person__pets__resolver } from '../../plugins/graphql/Person$fields';
import {
  Pet$age as Pet__age__resolver,
  Pet$name as Pet__name__resolver,
  Pet$species as Pet__species__resolver,
  Pet$tagline as Pet__tagline__resolver,
} from '../../plugins/graphql/Pet$fields';
import { PetConnection$edges as PetConnection__edges__resolver } from '../../plugins/graphql/PetConnection$fields';
import { PetEdge$node as PetEdge__node__resolver } from '../../plugins/graphql/PetEdge$fields';
import {
  Root$newsfeed as Root__newsfeed__resolver,
  Root$pets as Root__pets__resolver,
  Root$viewer as Root__viewer__resolver,
} from '../../plugins/graphql/Root$fields';
import { request as $2$request } from '../../plugins/graphql/requests/NewsfeedItem_0a2574fccac9f6d3';
import { request as $request } from '../../plugins/graphql/requests/Pet_161364088a29c6b1';
import { request } from '../../plugins/graphql/requests/Query_55b5192cf35f51ae';
import type { GraphQLFetch, GraphQLStore } from '../../types';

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
            value: [
              {
                kind: 'Literal',
                value: 5,
              },
              {
                kind: 'Object',
                value: [
                  [
                    'kind',
                    {
                      kind: 'Literal',
                      value: 'Option.None',
                    },
                  ],
                  [
                    'value',
                    {
                      kind: 'Literal',
                      value: null,
                    },
                  ],
                ],
              },
              {
                kind: 'Object',
                value: [
                  [
                    'kind',
                    {
                      kind: 'Literal',
                      value: 'Option.Some',
                    },
                  ],
                  [
                    'value',
                    {
                      kind: 'Object',
                      value: [
                        [
                          'hasBestFriend',
                          {
                            kind: 'Object',
                            value: [
                              [
                                'kind',
                                {
                                  kind: 'Literal',
                                  value: 'Option.None',
                                },
                              ],
                              [
                                'value',
                                {
                                  kind: 'Literal',
                                  value: null,
                                },
                              ],
                            ],
                          },
                        ],
                        [
                          'minimumAge',
                          {
                            kind: 'Literal',
                            value: 0,
                          },
                        ],
                        [
                          'species',
                          {
                            kind: 'Object',
                            value: [
                              [
                                'kind',
                                {
                                  kind: 'Literal',
                                  value: 'Option.Some',
                                },
                              ],
                              [
                                'value',
                                {
                                  kind: 'List',
                                  value: [
                                    {
                                      kind: 'Object',
                                      value: [
                                        [
                                          'kind',
                                          {
                                            kind: 'Literal',
                                            value: 'Species.CAT',
                                          },
                                        ],
                                        [
                                          'value',
                                          {
                                            kind: 'Literal',
                                            value: null,
                                          },
                                        ],
                                      ],
                                    },
                                  ],
                                },
                              ],
                            ],
                          },
                        ],
                      ],
                    },
                  ],
                ],
              },
              {
                kind: 'Object',
                value: [
                  [
                    'kind',
                    {
                      kind: 'Literal',
                      value: 'PetOrder.AGE',
                    },
                  ],
                  [
                    'value',
                    {
                      kind: 'Literal',
                      value: null,
                    },
                  ],
                ],
              },
              {
                kind: 'Literal',
                value: 3,
              },
            ],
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
      kind: 'ConstructField',
      field: Root__favoritePet__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructField',
      field: Root__newsfeed__resolver,
      selfKey: null,
      args: [
        [
          'first',
          {
            kind: 'Literal',
            value: 5,
          },
        ],
        [
          'after',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              ],
              [
                'value',
                {
                  kind: 'Literal',
                  value: null,
                },
              ],
            ],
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
      nested: getRecordPlan2,
    },
    {
      kind: 'ConstructField',
      field: Root__pets__resolver,
      selfKey: null,
      args: [
        [
          'filter',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'Option.Some',
                },
              ],
              [
                'value',
                {
                  kind: 'Object',
                  value: [
                    [
                      'hasBestFriend',
                      {
                        kind: 'Object',
                        value: [
                          [
                            'kind',
                            {
                              kind: 'Literal',
                              value: 'Option.None',
                            },
                          ],
                          [
                            'value',
                            {
                              kind: 'Literal',
                              value: null,
                            },
                          ],
                        ],
                      },
                    ],
                    [
                      'minimumAge',
                      {
                        kind: 'Literal',
                        value: 0,
                      },
                    ],
                    [
                      'species',
                      {
                        kind: 'Object',
                        value: [
                          [
                            'kind',
                            {
                              kind: 'Literal',
                              value: 'Option.Some',
                            },
                          ],
                          [
                            'value',
                            {
                              kind: 'List',
                              value: [
                                {
                                  kind: 'Object',
                                  value: [
                                    [
                                      'kind',
                                      {
                                        kind: 'Literal',
                                        value: 'Species.CAT',
                                      },
                                    ],
                                    [
                                      'value',
                                      {
                                        kind: 'Literal',
                                        value: null,
                                      },
                                    ],
                                  ],
                                },
                              ],
                            },
                          ],
                        ],
                      },
                    ],
                  ],
                },
              ],
            ],
          },
        ],
        [
          'orderBy',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'PetOrder.AGE',
                },
              ],
              [
                'value',
                {
                  kind: 'Literal',
                  value: null,
                },
              ],
            ],
          },
        ],
        [
          'first',
          {
            kind: 'Literal',
            value: 3,
          },
        ],
        [
          'after',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              ],
              [
                'value',
                {
                  kind: 'Literal',
                  value: null,
                },
              ],
            ],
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
      nested: getRecordPlan3,
    },
    {
      kind: 'ConstructField',
      field: Root__viewer__resolver,
      selfKey: null,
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
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__HomePage__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'favoritePet' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'newsfeed' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'pets' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'viewer' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: $request,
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
      kind: 'ConstructOpaqueField',
      field: Pet__age__resolver,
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
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__name__resolver,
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
      field: Pet__species__resolver,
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
      field: Pet__tagline__resolver,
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
      field: Pet__PetCard__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'age' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'id' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'species' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'tagline' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: NewsfeedConnection__edges__resolver,
      selfKey: null,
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
      nested: getRecordPlan5,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: PetConnection__edges__resolver,
      selfKey: null,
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
      nested: getRecordPlan6,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Person__pets__resolver,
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
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'pets' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: NewsfeedEdge__node__resolver,
      selfKey: null,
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
      nested: getRecordPlan8,
    },
    {
      kind: 'ConstructOpaqueField',
      field: NewsfeedEdge__NewsfeedEntry__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'node' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'NewsfeedEntry' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: PetEdge__node__resolver,
      selfKey: null,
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
      nested: getRecordPlan9,
    },
    {
      kind: 'ConstructOpaqueField',
      field: PetEdge__PetOfEdge__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'node' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetOfEdge' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: Pet__age__resolver,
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
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__name__resolver,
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
      field: Pet__species__resolver,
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
      field: Pet__tagline__resolver,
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
      field: Pet__PetCard__resolver,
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
          alias: 'species' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'tagline' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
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
      field: selectVariant('NewsfeedItem.Advertisement'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan10,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('NewsfeedItem.BlogPost'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan11,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('NewsfeedItem.CheckIn'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan12,
    },
    {
      kind: 'Loadable',
      plan: getRecordPlan13,
      capturedVariables: [],
      capturedValues: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Advertisement' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'BlogPost' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'CheckIn' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'loadDetails' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: Pet__age__resolver,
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
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__name__resolver,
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
      field: Pet__species__resolver,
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
      field: Pet__tagline__resolver,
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
      field: Pet__PetCard__resolver,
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
          alias: 'species' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'tagline' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: Advertisement__message__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'message' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan11: NestedPlan | null = null;
const getRecordPlan11 = (): NestedPlan => (recordPlan11 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: BlogPost__title__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'title' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan12: NestedPlan | null = null;
const getRecordPlan12 = (): NestedPlan => (recordPlan12 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: CheckIn__location__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'location' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: $2$request,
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
      kind: 'ConstructField',
      field: selectVariant('NewsfeedItem.Advertisement'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan14,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('NewsfeedItem.BlogPost'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan15,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('NewsfeedItem.CheckIn'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan16,
    },
    {
      kind: 'ConstructOpaqueField',
      field: NewsfeedItem__NewsfeedDetails__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Advertisement' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'BlogPost' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'CheckIn' as SelectionName,
          valueIndex: 3 as ValueIndex,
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
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: Advertisement__advertiser__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'advertiser' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan15: NestedPlan | null = null;
const getRecordPlan15 = (): NestedPlan => (recordPlan15 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: BlogPost__content__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'content' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan16: NestedPlan | null = null;
const getRecordPlan16 = (): NestedPlan => (recordPlan16 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: CheckIn__time__resolver,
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
  ],
  selectionSets: [
    readFields([
      {
        alias: 'time' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}) =>
  execute(getRecordPlan0().steps, [], globals, null) as ItemCleanupPair<
    Root__HomePage__output_type
  >;
