import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { outputRecord } from '../../../outputRecord';
import { readLinks } from '../../../readLinks';

export const graphqlField = { type: 'Pet' as TypeName, field: 'owners' as FieldName, args: [], link: 'Person' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Pet$owners = readLinks(graphqlField, outputRecord<import('../../../../../types').Person>);
