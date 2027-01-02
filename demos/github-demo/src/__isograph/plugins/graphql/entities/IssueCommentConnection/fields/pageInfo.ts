import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { readField } from '../../../readField';

export const graphqlField = { type: 'IssueCommentConnection' as TypeName, field: 'pageInfo' as FieldName, args: [], link: 'PageInfo' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const IssueCommentConnection$pageInfo = readField(graphqlField, (value) => value as import('../../../../../types').PageInfo);
