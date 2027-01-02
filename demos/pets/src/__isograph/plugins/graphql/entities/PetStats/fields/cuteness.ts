import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { readField } from '../../../readField';

export const graphqlField = { type: 'PetStats' as TypeName, field: 'cuteness' as FieldName, args: [], link: null, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const PetStats$cuteness = readField(graphqlField, (value) => value as number);
