import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputList } from '../../../inputList';
import { inputOption } from '../../../inputOption';
import { readField } from '../../../readField';
import { RepositoryAffiliation$input } from '../../../entities/RepositoryAffiliation/input';
import { RepositoryOrder$input } from '../../../entities/RepositoryOrder/input';
import { RepositoryPrivacy$input } from '../../../entities/RepositoryPrivacy/input';
import { RepositoryVisibility$input } from '../../../entities/RepositoryVisibility/input';

export const graphqlField = { type: 'User' as TypeName, field: 'repositories' as FieldName, args: [{ name: 'affiliations' as ArgumentName, convert: inputOption(inputList(inputOption(RepositoryAffiliation$input))) }, { name: 'after' as ArgumentName, convert: inputOption((value) => value) }, { name: 'before' as ArgumentName, convert: inputOption((value) => value) }, { name: 'first' as ArgumentName, convert: inputOption((value) => value) }, { name: 'hasIssuesEnabled' as ArgumentName, convert: inputOption((value) => value) }, { name: 'isArchived' as ArgumentName, convert: inputOption((value) => value) }, { name: 'isFork' as ArgumentName, convert: inputOption((value) => value) }, { name: 'isLocked' as ArgumentName, convert: inputOption((value) => value) }, { name: 'last' as ArgumentName, convert: inputOption((value) => value) }, { name: 'orderBy' as ArgumentName, convert: inputOption(RepositoryOrder$input) }, { name: 'ownerAffiliations' as ArgumentName, convert: inputOption(inputList(inputOption(RepositoryAffiliation$input))) }, { name: 'privacy' as ArgumentName, convert: inputOption(RepositoryPrivacy$input) }, { name: 'visibility' as ArgumentName, convert: inputOption(RepositoryVisibility$input) }], link: 'RepositoryConnection' as TypeName, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const User$repositories = readField(graphqlField, (value) => value as import('../../../../../types').RepositoryConnection);
