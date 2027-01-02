import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Pet' as TypeName, field: 'stats' as FieldName, args: [], link: 'PetStats' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Pet$stats = readField(graphqlField, outputOption((value) => value as import('../../../../../types').PetStats));
