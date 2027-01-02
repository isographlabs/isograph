import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputList } from '../../../outputList';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Pet' as TypeName, field: 'potentialBestFriends' as FieldName, args: [], link: 'Pet' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Pet$potentialBestFriends = readField(graphqlField, outputList(outputRecord<import('../../../../../types').Pet>));
