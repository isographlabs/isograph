import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputList } from '../../../outputList';
import { readField } from '../../../readField';

export const graphqlField = { type: 'PetConnection' as TypeName, field: 'edges' as FieldName, args: [], link: 'PetEdge' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const PetConnection$edges = readField(graphqlField, outputList((value) => value as import('../../../../../types').PetEdge));
