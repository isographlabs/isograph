import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { outputOption } from '../../../outputOption';
import { outputRecord } from '../../../outputRecord';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'repository' as FieldName, args: [{ name: 'followRenames' as ArgumentName, convert: inputOption((value) => value) }, { name: 'name' as ArgumentName, convert: (value) => value }, { name: 'owner' as ArgumentName, convert: (value) => value }], link: 'Repository' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Root$repository = readField(graphqlField, outputOption(outputRecord<import('../../../../../types').Repository>));
