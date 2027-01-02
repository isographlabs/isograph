import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Repository' as TypeName, field: 'description' as FieldName, args: [], link: null, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Repository$description = readField(graphqlField, outputOption((value) => value as string));
