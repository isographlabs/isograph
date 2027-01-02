import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { readField } from '../../../readField';
import { PetFilter$input } from '../../../entities/PetFilter/input';
import { PetOrder$input } from '../../../entities/PetOrder/input';

export const graphqlField = { type: 'Query' as TypeName, field: 'pets' as FieldName, args: [{ name: 'filter' as ArgumentName, convert: inputOption(PetFilter$input) }, { name: 'orderBy' as ArgumentName, convert: PetOrder$input }, { name: 'first' as ArgumentName, convert: (value) => value }, { name: 'after' as ArgumentName, convert: inputOption((value) => value) }], link: 'PetConnection' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Root$pets = readField(graphqlField, (value) => value as import('../../../../../types').PetConnection);
