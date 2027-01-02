import type { ConvertInput } from '../../store';

const values = {
  'RepositoryAffiliation.COLLABORATOR': 'COLLABORATOR',
  'RepositoryAffiliation.ORGANIZATION_MEMBER': 'ORGANIZATION_MEMBER',
  'RepositoryAffiliation.OWNER': 'OWNER',
};
export const RepositoryAffiliation$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').RepositoryAffiliation).kind];
