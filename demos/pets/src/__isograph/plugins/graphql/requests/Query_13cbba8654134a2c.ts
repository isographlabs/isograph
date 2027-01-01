import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import { sendRequest } from '../fetch';

export const request = sendRequest("query { pet____id___s_pet_2d1: pet(id: \"pet-1\") { id age name tagline } pet____id___s_pet_2d2: pet(id: \"pet-2\") { id age name tagline } pet____id___s_pet_2d3: pet(id: \"pet-3\") { id age name tagline } pet____id___s_pet_2d4: pet(id: \"pet-4\") { id age name tagline } pet____id___s_pet_2d5: pet(id: \"pet-5\") { id age name tagline } pet____id___s_pet_2d6: pet(id: \"pet-6\") { id age name tagline } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'pet____id___s_pet_2d1' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-1" } }],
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
    responseKey: 'pet____id___s_pet_2d2' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-2" } }],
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
    responseKey: 'pet____id___s_pet_2d3' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-3" } }],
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
    responseKey: 'pet____id___s_pet_2d4' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-4" } }],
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
    responseKey: 'pet____id___s_pet_2d5' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-5" } }],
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
    responseKey: 'pet____id___s_pet_2d6' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: "pet-6" } }],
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
], []);
