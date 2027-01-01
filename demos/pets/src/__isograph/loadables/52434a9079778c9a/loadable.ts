import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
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
import type { Root__HomePage__output_type } from '../../entities/Root/fields/HomePage/output_type';
import { Person$pets as Person__pets__resolver } from '../../plugins/graphql/entities/Person/fields/pets';
import { Pet$age as Pet__age__resolver } from '../../plugins/graphql/entities/Pet/fields/age';
import { Pet$name as Pet__name__resolver } from '../../plugins/graphql/entities/Pet/fields/name';
import { Pet$tagline as Pet__tagline__resolver } from '../../plugins/graphql/entities/Pet/fields/tagline';
import { Root$viewer as Root__viewer__resolver } from '../../plugins/graphql/entities/Root/fields/viewer';
import { request } from '../../plugins/graphql/requests/Query_66c6b8bb1d04a7af';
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
      kind: 'ConstructField',
      field: Root__viewer__resolver,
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
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__HomePage__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'viewer' as SelectionName,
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
      field: Person__pets__resolver,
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
      nested: getRecordPlan2,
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
}) =>
  execute(getRecordPlan0().steps, [], globals, null) as ItemCleanupPair<
    Root__HomePage__output_type
  >;
