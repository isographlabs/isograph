import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputOption } from '../../../outputOption';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'pet' as FieldName, args: [{ name: 'id' as ArgumentName, convert: (value) => value }], link: 'Pet' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Root$pet = readField(graphqlField, outputOption(outputRecord<import('../../../../../types').Pet>));
