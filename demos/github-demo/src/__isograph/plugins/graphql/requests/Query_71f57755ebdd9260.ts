import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';
import { inputOption } from '../inputOption';

export const request = sendRequest("query ($v0: String!, $v1: String) { user__v0: user(login: $v0) { id bio login name repositories____after___v_v1____first___l_18____orderBy___o__7bdirection_3a_20DESC_2c_20field_3a_20PUSHED_5fAT_7d____ownerAffiliations___a__5bOWNER_5d: repositories(after: $v1, first: 18, orderBy: {direction: DESC, field: PUSHED_AT}, ownerAffiliations: [OWNER]) { nodes { id description isPrivate nameWithOwner stargazerCount } pageInfo { endCursor hasNextPage } } } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'user__v0' as ResponseKey,
    field: 'user' as FieldName,
    args: [{ name: 'login' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 0 as GraphQLVariableIndex } }],
    nullable: [true],
    link: {
      type: 'User' as TypeName,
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
          responseKey: 'bio' as ResponseKey,
          field: 'bio' as FieldName,
          args: [],
          nullable: [true],
          link: null
        },
        {
          responseKey: 'login' as ResponseKey,
          field: 'login' as FieldName,
          args: [],
          nullable: [false],
          link: null
        },
        {
          responseKey: 'name' as ResponseKey,
          field: 'name' as FieldName,
          args: [],
          nullable: [true],
          link: null
        },
        {
          responseKey: 'repositories____after___v_v1____first___l_18____orderBy___o__7bdirection_3a_20DESC_2c_20field_3a_20PUSHED_5fAT_7d____ownerAffiliations___a__5bOWNER_5d' as ResponseKey,
          field: 'repositories' as FieldName,
          args: [{ name: 'after' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 1 as GraphQLVariableIndex } }, { name: 'first' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: 18 } }, { name: 'orderBy' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Object', fields: [{ name: 'direction' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Enum', value: 'DESC' } }, { name: 'field' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Enum', value: 'PUSHED_AT' } }] } }, { name: 'ownerAffiliations' as ArgumentName, value: { kind: 'GraphQLArgumentValue.List', items: [{ kind: 'GraphQLArgumentValue.Enum', value: 'OWNER' }] } }],
          nullable: [false],
          link: {
            type: 'RepositoryConnection' as TypeName,
            identity: 'Path',
            listDepth: 0 as ListDepth,
            selections: [
              {
                responseKey: 'nodes' as ResponseKey,
                field: 'nodes' as FieldName,
                args: [],
                nullable: [true, true],
                link: {
                  type: 'Repository' as TypeName,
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
                      responseKey: 'description' as ResponseKey,
                      field: 'description' as FieldName,
                      args: [],
                      nullable: [true],
                      link: null
                    },
                    {
                      responseKey: 'isPrivate' as ResponseKey,
                      field: 'isPrivate' as FieldName,
                      args: [],
                      nullable: [false],
                      link: null
                    },
                    {
                      responseKey: 'nameWithOwner' as ResponseKey,
                      field: 'nameWithOwner' as FieldName,
                      args: [],
                      nullable: [false],
                      link: null
                    },
                    {
                      responseKey: 'stargazerCount' as ResponseKey,
                      field: 'stargazerCount' as FieldName,
                      args: [],
                      nullable: [false],
                      link: null
                    }
                  ]
                }
              },
              {
                responseKey: 'pageInfo' as ResponseKey,
                field: 'pageInfo' as FieldName,
                args: [],
                nullable: [false],
                link: {
                  type: 'PageInfo' as TypeName,
                  identity: 'Path',
                  listDepth: 0 as ListDepth,
                  selections: [
                    {
                      responseKey: 'endCursor' as ResponseKey,
                      field: 'endCursor' as FieldName,
                      args: [],
                      nullable: [true],
                      link: null
                    },
                    {
                      responseKey: 'hasNextPage' as ResponseKey,
                      field: 'hasNextPage' as FieldName,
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
], [(value) => value, inputOption((value) => value)]);
