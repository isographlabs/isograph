import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import type { GraphQLVariableIndex } from '../validateGraphqlResponse';
import { sendRequest } from '../fetch';

export const request = sendRequest("query ($v0: String!, $v1: String!) { repository____followRenames___l_true____name___v_v0____owner___v_v1: repository(followRenames: true, name: $v0, owner: $v1) { id description isPrivate nameWithOwner stargazerCount } }", 'Query', 'Query' as TypeName, [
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
  }
], [(value) => value, (value) => value]);
