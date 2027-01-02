import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node(id: $id) { ... on Pet { id checkIns____skip___l_0: checkIns(skip: 0) { id } favoritePhrase nicknames owners { id } potentialBestFriends { id age name tagline } stats { cuteness } } } viewer { id } }", 'Node', 'Query' as TypeName, [
  {
    responseKey: 'node' as ResponseKey,
    field: 'node' as FieldName,
    args: [{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 'Id' } }],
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
          responseKey: 'checkIns____skip___l_0' as ResponseKey,
          field: 'checkIns' as FieldName,
          args: [{ name: 'skip' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: 0 } }],
          nullable: [false, false],
          link: {
            type: 'CheckIn' as TypeName,
            identity: 'Id',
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
            identity: 'Id',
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
          responseKey: 'potentialBestFriends' as ResponseKey,
          field: 'potentialBestFriends' as FieldName,
          args: [],
          nullable: [false, false],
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
        },
        {
          responseKey: 'stats' as ResponseKey,
          field: 'stats' as FieldName,
          args: [],
          nullable: [true],
          link: {
            type: 'PetStats' as TypeName,
            identity: 'Path',
            listDepth: 0 as ListDepth,
            selections: [
              {
                responseKey: 'cuteness' as ResponseKey,
                field: 'cuteness' as FieldName,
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
      identity: 'Id',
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
], []);
