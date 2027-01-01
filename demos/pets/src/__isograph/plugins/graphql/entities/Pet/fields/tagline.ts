import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Pet' as TypeName, field: 'tagline' as FieldName, args: [], link: null, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Pet$tagline = readField(graphqlField, (value) => value as string);
