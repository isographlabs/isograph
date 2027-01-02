import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputList } from '../../../inputList';
import { inputOption } from '../../../inputOption';
import { readField } from '../../../readField';
import { IssueOrder$input } from '../../../entities/IssueOrder/input';
import { PullRequestState$input } from '../../../entities/PullRequestState/input';

export const graphqlField = { type: 'Repository' as TypeName, field: 'pullRequests' as FieldName, args: [{ name: 'after' as ArgumentName, convert: inputOption((value) => value) }, { name: 'baseRefName' as ArgumentName, convert: inputOption((value) => value) }, { name: 'before' as ArgumentName, convert: inputOption((value) => value) }, { name: 'first' as ArgumentName, convert: inputOption((value) => value) }, { name: 'headRefName' as ArgumentName, convert: inputOption((value) => value) }, { name: 'labels' as ArgumentName, convert: inputOption(inputList((value) => value)) }, { name: 'last' as ArgumentName, convert: inputOption((value) => value) }, { name: 'orderBy' as ArgumentName, convert: inputOption(IssueOrder$input) }, { name: 'states' as ArgumentName, convert: inputOption(inputList(PullRequestState$input)) }], link: 'PullRequestConnection' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Repository$pullRequests = readField(graphqlField, (value) => value as import('../../../../../types').PullRequestConnection);
