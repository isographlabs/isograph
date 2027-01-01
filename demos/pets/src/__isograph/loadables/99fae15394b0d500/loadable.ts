import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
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
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import { PetDetails as Pet__PetDetails__resolver } from '../../../PetDetails.tsx';
import { PetPage as Root__PetPage__resolver } from '../../../PetPage.tsx';
import type { Root__PetPage__output_type } from '../../entities/Root/fields/PetPage/output_type';
import { Pet$age as Pet__age__resolver } from '../../plugins/graphql/entities/Pet/fields/age';
import { Pet$favoritePhrase as Pet__favoritePhrase__resolver } from '../../plugins/graphql/entities/Pet/fields/favoritePhrase';
import { Pet$name as Pet__name__resolver } from '../../plugins/graphql/entities/Pet/fields/name';
import { Pet$nicknames as Pet__nicknames__resolver } from '../../plugins/graphql/entities/Pet/fields/nicknames';
import { Pet$potentialBestFriends as Pet__potentialBestFriends__resolver } from '../../plugins/graphql/entities/Pet/fields/potentialBestFriends';
import { Pet$tagline as Pet__tagline__resolver } from '../../plugins/graphql/entities/Pet/fields/tagline';
import { Root$pet as Root__pet__resolver } from '../../plugins/graphql/entities/Root/fields/pet';
import { request as $request } from '../../plugins/graphql/requests/Pet_953834f1e550f513';
import { request } from '../../plugins/graphql/requests/Query_02ca3567fc9e9ba9';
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
      kind: 'ConstructField',
      field: Root__pet__resolver,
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
      field: Root__PetPage__resolver,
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
      kind: 'ConstructOpaqueField',
      field: Pet__tagline__resolver,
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
          alias: 'tagline' as SelectionName,
          valueIndex: 3 as ValueIndex,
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
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'loadDetails' as SelectionName,
        valueIndex: 5 as ValueIndex,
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
      kind: 'ConstructOpaqueField',
      field: Pet__favoritePhrase__resolver,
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
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__nicknames__resolver,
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
    },
    {
      kind: 'ConstructField',
      field: Pet__potentialBestFriends__resolver,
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
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Pet__PetDetails__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'favoritePhrase' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'nicknames' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'potentialBestFriends' as SelectionName,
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
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: Pet__age__resolver,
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
      kind: 'ConstructOpaqueField',
      field: Pet__tagline__resolver,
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
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [id: string]) =>
  execute(getRecordPlan0().steps, parameters, globals, null) as ItemCleanupPair<
    Root__PetPage__output_type
  >;
