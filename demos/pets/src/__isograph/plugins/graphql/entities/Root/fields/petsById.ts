import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputList } from '../../../inputList';
import { outputList } from '../../../outputList';
import { outputOption } from '../../../outputOption';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'petsById' as FieldName, args: [{ name: 'ids' as ArgumentName, convert: inputList((value) => value) }], link: 'Pet' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Root$petsById = readField(graphqlField, outputList(outputOption(outputRecord<import('../../../../../types').Pet>)));
