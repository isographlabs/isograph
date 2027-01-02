import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const graphqlField = { type: 'PageInfo' as TypeName, field: 'endCursor' as FieldName, args: [], link: null, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const PageInfo$endCursor = readField(graphqlField, outputOption((value) => value as string));
