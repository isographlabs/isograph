import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import {
  execute,
  readFields,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { ActivityEntry as Activity__ActivityEntry__resolver } from '../../../ActivityEntry.tsx';
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import { PetDetails as Pet__PetDetails__resolver } from '../../../PetDetails.tsx';
import { PetPage as Root__PetPage__resolver } from '../../../PetPage.tsx';
import { StatsList as PetStats__StatsList__resolver } from '../../../StatsList.tsx';
import type { Root__PetPage__output_type } from '../../entities/Root/fields/PetPage/output_type';
import { Activity$time as Activity__time__resolver } from '../../plugins/graphql/Activity$fields';
import {
  CheckIn$location as CheckIn__location__resolver,
  CheckIn$time as CheckIn__time__resolver,
} from '../../plugins/graphql/CheckIn$fields';
import {
  Pet$activities as Pet__activities__resolver,
  Pet$age as Pet__age__resolver,
  Pet$checkIns as Pet__checkIns__resolver,
  Pet$favoritePhrase as Pet__favoritePhrase__resolver,
  Pet$name as Pet__name__resolver,
  Pet$nicknames as Pet__nicknames__resolver,
  Pet$potentialBestFriends as Pet__potentialBestFriends__resolver,
  Pet$species as Pet__species__resolver,
  Pet$stats as Pet__stats__resolver,
  Pet$tagline as Pet__tagline__resolver,
  Pet$vetVisits as Pet__vetVisits__resolver,
} from '../../plugins/graphql/Pet$fields';
import {
  PetStats$cuteness as PetStats__cuteness__resolver,
  PetStats$intelligence as PetStats__intelligence__resolver,
} from '../../plugins/graphql/PetStats$fields';
import { Root$pet as Root__pet__resolver } from '../../plugins/graphql/Root$fields';
import { VetVisit$reason as VetVisit__reason__resolver } from '../../plugins/graphql/VetVisit$fields';
import { request as $request } from '../../plugins/graphql/requests/Pet_291c88cd611a8dc2';
import { request } from '../../plugins/graphql/requests/Query_1061d661f5ac5f0e';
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
                kind: 'Variable',
                index: 0 as VariableIndex,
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
      field: Root__pet__resolver,
      selfKey: null,
      args: [
        [
          'id',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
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
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__PetPage__resolver,
      selfKey: null,
      args: [
        [
          'id',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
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
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan2,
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
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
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
    {
      kind: 'Loadable',
      plan: getRecordPlan3,
      capturedVariables: [],
      capturedValues: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'PetCard' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'loadDetails' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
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
            value: [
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
                      kind: 'Literal',
                      value: 3,
                    },
                  ],
                ],
              },
              {
                kind: 'Literal',
                value: 0,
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
      field: Pet__activities__resolver,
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
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructField',
      field: Pet__checkIns__resolver,
      selfKey: 'id',
      args: [
        [
          'limit',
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
                  kind: 'Literal',
                  value: 3,
                },
              ],
            ],
          },
        ],
        [
          'skip',
          {
            kind: 'Literal',
            value: 0,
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
      nested: getRecordPlan5,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__favoritePhrase__resolver,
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
      field: Pet__nicknames__resolver,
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
      field: Pet__potentialBestFriends__resolver,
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
      nested: getRecordPlan6,
    },
    {
      kind: 'ConstructField',
      field: Pet__stats__resolver,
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
    {
      kind: 'ConstructField',
      field: Pet__vetVisits__resolver,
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
      nested: getRecordPlan8,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__PetDetails__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'activities' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'checkIns' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'favoritePhrase' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'nicknames' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'potentialBestFriends' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'stats' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
        {
          alias: 'vetVisits' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Activity.CheckIn'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan9,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Activity.VetVisit'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan10,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Activity__time__resolver,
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
    },
    {
      kind: 'ConstructOpaqueField',
      field: Activity__ActivityEntry__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'CheckIn' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'VetVisit' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'time' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'ActivityEntry' as SelectionName,
        valueIndex: 3 as ValueIndex,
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
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'location' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'time' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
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
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan11,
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
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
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
      kind: 'ConstructOpaqueField',
      field: VetVisit__reason__resolver,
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
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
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
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: VetVisit__reason__resolver,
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
        alias: 'reason' as SelectionName,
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
      field: PetStats__cuteness__resolver,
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
    },
    {
      kind: 'ConstructOpaqueField',
      field: PetStats__intelligence__resolver,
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
    },
    {
      kind: 'ConstructOpaqueField',
      field: PetStats__StatsList__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'cuteness' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'intelligence' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'StatsList' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [id: string]) =>
  execute(getRecordPlan0().steps, parameters, globals, null) as ItemCleanupPair<
    Root__PetPage__output_type
  >;
