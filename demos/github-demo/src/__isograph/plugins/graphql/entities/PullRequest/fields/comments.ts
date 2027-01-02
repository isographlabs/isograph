import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { readField } from '../../../readField';
import { IssueCommentOrder$input } from '../../../entities/IssueCommentOrder/input';

export const graphqlField = { type: 'PullRequest' as TypeName, field: 'comments' as FieldName, args: [{ name: 'after' as ArgumentName, convert: inputOption((value) => value) }, { name: 'before' as ArgumentName, convert: inputOption((value) => value) }, { name: 'first' as ArgumentName, convert: inputOption((value) => value) }, { name: 'last' as ArgumentName, convert: inputOption((value) => value) }, { name: 'orderBy' as ArgumentName, convert: inputOption(IssueCommentOrder$input) }], link: 'IssueCommentConnection' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const PullRequest$comments = readField(graphqlField, (value) => value as import('../../../../../types').IssueCommentConnection);
