import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputList } from '../../../outputList';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Pet' as TypeName, field: 'nicknames' as FieldName, args: [], link: null, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Pet$nicknames = readField(graphqlField, outputList((value) => value as string));
