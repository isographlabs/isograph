import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import { sendRequest } from '../fetch';

export const request = sendRequest("query { petsById____ids___a__5b_22pet_2d1_22_2c_20_22pet_2d2_22_2c_20_22pet_2d3_22_2c_20_22pet_2d4_22_2c_20_22pet_2d5_22_2c_20_22pet_2d6_22_5d: petsById(ids: [\"pet-1\", \"pet-2\", \"pet-3\", \"pet-4\", \"pet-5\", \"pet-6\"]) { id age name tagline } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'petsById____ids___a__5b_22pet_2d1_22_2c_20_22pet_2d2_22_2c_20_22pet_2d3_22_2c_20_22pet_2d4_22_2c_20_22pet_2d5_22_2c_20_22pet_2d6_22_5d' as ResponseKey,
    field: 'petsById' as FieldName,
    args: [{ name: 'ids' as ArgumentName, value: { kind: 'GraphQLArgumentValue.List', items: [{ kind: 'GraphQLArgumentValue.Literal', value: "pet-1" }, { kind: 'GraphQLArgumentValue.Literal', value: "pet-2" }, { kind: 'GraphQLArgumentValue.Literal', value: "pet-3" }, { kind: 'GraphQLArgumentValue.Literal', value: "pet-4" }, { kind: 'GraphQLArgumentValue.Literal', value: "pet-5" }, { kind: 'GraphQLArgumentValue.Literal', value: "pet-6" }] } }],
    nullable: [false, true],
    link: {
      type: 'Pet' as TypeName,
      identity: 'Id',
      listDepth: 1 as ListDepth,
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
