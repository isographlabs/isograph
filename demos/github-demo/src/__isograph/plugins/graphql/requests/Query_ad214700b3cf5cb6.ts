import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';
import { inputOption } from '../inputOption';

export const request = sendRequest("query ($v0: String!, $v1: String!, $v2: Int!, $v3: String, $v4: Int!) { repository____followRenames___l_true____name___v_v0____owner___v_v1: repository(followRenames: true, name: $v0, owner: $v1) { id pullRequest__v2: pullRequest(number: $v2) { id comments__v3__v4: comments(after: $v3, first: $v4) { nodes { id body } pageInfo { endCursor hasNextPage } } } } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'repository____followRenames___l_true____name___v_v0____owner___v_v1' as ResponseKey,
    field: 'repository' as FieldName,
    args: [{ name: 'followRenames' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: true } }, { name: 'name' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 0 as GraphQLVariableIndex } }, { name: 'owner' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 1 as GraphQLVariableIndex } }],
    nullable: [true],
    link: {
      type: 'Repository' as TypeName,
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
          responseKey: 'pullRequest__v2' as ResponseKey,
          field: 'pullRequest' as FieldName,
          args: [{ name: 'number' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 2 as GraphQLVariableIndex } }],
          nullable: [true],
          link: {
            type: 'PullRequest' as TypeName,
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
                responseKey: 'comments__v3__v4' as ResponseKey,
                field: 'comments' as FieldName,
                args: [{ name: 'after' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 3 as GraphQLVariableIndex } }, { name: 'first' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 4 as GraphQLVariableIndex } }],
                nullable: [false],
                link: {
                  type: 'IssueCommentConnection' as TypeName,
                  identity: 'Path',
                  listDepth: 0 as ListDepth,
                  selections: [
                    {
                      responseKey: 'nodes' as ResponseKey,
                      field: 'nodes' as FieldName,
                      args: [],
                      nullable: [true, true],
                      link: {
                        type: 'IssueComment' as TypeName,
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
                            responseKey: 'body' as ResponseKey,
                            field: 'body' as FieldName,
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
      ]
    }
  }
], [(value) => value, (value) => value, (value) => value, inputOption((value) => value), (value) => value]);
