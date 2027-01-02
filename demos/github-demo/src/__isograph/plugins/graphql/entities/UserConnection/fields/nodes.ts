import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputList } from '../../../outputList';
import { outputOption } from '../../../outputOption';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'UserConnection' as TypeName, field: 'nodes' as FieldName, args: [], link: 'User' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const UserConnection$nodes = readField(graphqlField, outputOption(outputList(outputOption(outputRecord<import('../../../../../types').User>))));
