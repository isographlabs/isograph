import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName } from '../graphQLFieldKey';
import type { ResponseKey } from '../graphqlLinkValues';
import { sendRequest } from '../fetch';

export const request = sendRequest("query { viewer { id login name } }", 'Query', 'Query' as TypeName, [
  {
    responseKey: 'viewer' as ResponseKey,
    field: 'viewer' as FieldName,
    args: [],
    nullable: [false],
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
        }
      ]
    }
  }
], []);
