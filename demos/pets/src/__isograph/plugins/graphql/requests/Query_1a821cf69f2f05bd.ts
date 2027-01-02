import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';

export const request = sendRequest("query ($v0: ID!) { pet__v0: pet(id: $v0) { id age name tagline } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'pet__v0' as ResponseKey,
    field: 'pet' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 0 as GraphQLVariableIndex } }],
    nullable: [true],
    link: {
      type: 'Pet' as TypeName,
      identity: 'Id',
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
], [(value) => value]);
