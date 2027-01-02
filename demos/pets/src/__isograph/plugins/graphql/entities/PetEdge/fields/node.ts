import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'PetEdge' as TypeName, field: 'node' as FieldName, args: [], link: 'Pet' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const PetEdge$node = readField(graphqlField, outputRecord<import('../../../../../types').Pet>);
