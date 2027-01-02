import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputOption } from '../../../outputOption';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Repository' as TypeName, field: 'pullRequest' as FieldName, args: [{ name: 'number' as ArgumentName, convert: (value) => value }], link: 'PullRequest' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Repository$pullRequest = readField(graphqlField, outputOption(outputRecord<import('../../../../../types').PullRequest>));
