import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import { sendRequest } from '../fetch';

export const request = sendRequest("query { pets____orderBy___e_NAME____first___l_6: pets(orderBy: NAME, first: 6) { edges { node { id age name tagline } } } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'pets____orderBy___e_NAME____first___l_6' as ResponseKey,
    field: 'pets' as FieldName,
    args: [{ name: 'orderBy' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Enum', value: 'NAME' } }, { name: 'first' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: 6 } }],
    nullable: [false],
    link: {
      type: 'PetConnection' as TypeName,
      identity: 'Path',
      listDepth: 0 as ListDepth,
      selections: [
        {
          responseKey: 'edges' as ResponseKey,
          field: 'edges' as FieldName,
          args: [],
          nullable: [false, false],
          link: {
            type: 'PetEdge' as TypeName,
            identity: 'Path',
            listDepth: 1 as ListDepth,
            selections: [
              {
                responseKey: 'node' as ResponseKey,
                field: 'node' as FieldName,
                args: [],
                nullable: [false],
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
            ]
          }
        }
      ]
    }
  }
], []);
