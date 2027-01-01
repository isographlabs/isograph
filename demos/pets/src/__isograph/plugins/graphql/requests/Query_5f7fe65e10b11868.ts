import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';

export const request = sendRequest("query ($v0: ID!, $v1: ID!, $v2: ID!, $v3: ID!, $v4: ID!, $v5: ID!) { pet__v0: pet(id: $v0) { id age name tagline } pet__v1: pet(id: $v1) { id age name tagline } pet__v2: pet(id: $v2) { id age name tagline } pet__v3: pet(id: $v3) { id age name tagline } pet__v4: pet(id: $v4) { id age name tagline } pet__v5: pet(id: $v5) { id age name tagline } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'pet__v0' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 0 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  },
  {
    responseKey: 'pet__v1' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 1 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  },
  {
    responseKey: 'pet__v2' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 2 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  },
  {
    responseKey: 'pet__v3' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 3 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  },
  {
    responseKey: 'pet__v4' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 4 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  },
  {
    responseKey: 'pet__v5' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 5 as GraphQLVariableIndex }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'age' as ResponseKey,
          field: 'age' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'tagline' as ResponseKey,
          field: 'tagline' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  }
], [(value) => value, (value) => value, (value) => value, (value) => value, (value) => value, (value) => value]);
