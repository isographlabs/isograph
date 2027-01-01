import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'viewer' as FieldName, args: [], link: 'Person' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Root$viewer = readField(graphqlField, outputRecord<import('../../../../../types').Person>);
