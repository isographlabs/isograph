import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { outputRecord } from '../../../outputRecord';
import { readLinks } from '../../../readLinks';

export const graphqlField = { type: 'Pet' as TypeName, field: 'checkIns' as FieldName, args: [{ name: 'limit' as ArgumentName, convert: inputOption((value) => value) }, { name: 'skip' as ArgumentName, convert: (value) => value }], link: 'CheckIn' as TypeName, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Pet$checkIns = readLinks(graphqlField, outputRecord<import('../../../../../types').CheckIn>);
