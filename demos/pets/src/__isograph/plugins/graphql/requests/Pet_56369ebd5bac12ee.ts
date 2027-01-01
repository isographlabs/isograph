import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';
import { inputOption } from '../inputOption';

export const request = sendRequest("query ($id: ID!, $v0: Int, $v1: Int!) { node(id: $id) { ... on Pet { id checkIns__v0__v1: checkIns(limit: $v0, skip: $v1) { id } favoritePhrase nicknames owners { id } } } viewer { id } }", 'Node', 'Query' as TypeName, [
  {
    responseKey: 'node' as ResponseKey,
    field: 'node' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: 'Id' }],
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
          responseKey: 'checkIns__v0__v1' as ResponseKey,
          field: 'checkIns' as FieldName,
          args: [{ name: 'limit' as ArgumentName, value: 0 as GraphQLVariableIndex }, { name: 'skip' as ArgumentName, value: 1 as GraphQLVariableIndex }],
          nullable: [false, false],
          link: {
            type: 'CheckIn' as TypeName,
            listDepth: 1 as ListDepth,
            selections: [
              {
                responseKey: 'id' as ResponseKey,
                field: 'id' as FieldName,
                args: [],
                nullable: [false],
                link: null
              }
            ]
          }
        },
        {
          responseKey: 'favoritePhrase' as ResponseKey,
          field: 'favoritePhrase' as FieldName,
          args: [],
          nullable: [true],
          link: null
        },
        {
          responseKey: 'nicknames' as ResponseKey,
          field: 'nicknames' as FieldName,
          args: [],
          nullable: [false, false],
          link: null
        },
        {
          responseKey: 'owners' as ResponseKey,
          field: 'owners' as FieldName,
          args: [],
          nullable: [false, false],
          link: {
            type: 'Person' as TypeName,
            listDepth: 1 as ListDepth,
            selections: [
              {
                responseKey: 'id' as ResponseKey,
                field: 'id' as FieldName,
                args: [],
                nullable: [false],
                link: null
              }
            ]
          }
        }
      ]
    }
  },
  {
    responseKey: 'viewer' as ResponseKey,
    field: 'viewer' as FieldName,
    args: [],
    nullable: [false],
    link: {
      type: 'Person' as TypeName,
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'id' as ResponseKey,
          field: 'id' as FieldName,
          args: [],
          nullable: [false],
          link: null
        }
      ]
    }
  }
], [inputOption((value) => value), (value) => value]);
