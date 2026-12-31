import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import {
  execute,
  readFields,
  selectMember,
  wholeRecord,
} from '@isograph/runtime';
import { HomePage as Root__HomePage__resolver } from '../../../HomePage.tsx';
import { PetCard as Pet__PetCard__resolver } from '../../../PetCard.tsx';
import { favoritePet as Root__favoritePet__resolver } from '../../../favoritePet.ts';
import type { Root__HomePage__output_type } from '../../entities/Root/fields/HomePage/output_type';
import { Person$pets as Person__pets__resolver } from '../../plugins/graphql/Person$fields';
import {
  Pet$age as Pet__age__resolver,
  Pet$name as Pet__name__resolver,
  Pet$species as Pet__species__resolver,
  Pet$tagline as Pet__tagline__resolver,
} from '../../plugins/graphql/Pet$fields';
import { Query$viewer as Root__viewer__resolver } from '../../plugins/graphql/Query$fields';
import { endRequest } from '../../plugins/graphql/fetch';
import { request as $request } from '../../plugins/graphql/requests/Pet_bf7836f16086789f';
import { request } from '../../plugins/graphql/requests/Query_2e70a2bba5ae3f36';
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
      field: Root__favoritePet__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan1,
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
      nested: getRecordPlan2,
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
          alias: 'viewer' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: endRequest,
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
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 3 as ValueIndex,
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
    {
      kind: 'ConstructOpaqueField',
      field: endRequest,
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
      nested: getRecordPlan3,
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
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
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
export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}) =>
  execute(getRecordPlan0().steps, [], globals, null) as ItemCleanupPair<
    Root__HomePage__output_type
  >;
