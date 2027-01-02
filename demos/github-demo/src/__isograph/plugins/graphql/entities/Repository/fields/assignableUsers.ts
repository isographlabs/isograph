import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Repository' as TypeName, field: 'assignableUsers' as FieldName, args: [{ name: 'after' as ArgumentName, convert: inputOption((value) => value) }, { name: 'before' as ArgumentName, convert: inputOption((value) => value) }, { name: 'first' as ArgumentName, convert: inputOption((value) => value) }, { name: 'last' as ArgumentName, convert: inputOption((value) => value) }, { name: 'query' as ArgumentName, convert: inputOption((value) => value) }], link: 'UserConnection' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Repository$assignableUsers = readField(graphqlField, (value) => value as import('../../../../../types').UserConnection);
