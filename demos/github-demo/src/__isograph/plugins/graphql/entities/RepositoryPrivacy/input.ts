import type { ConvertInput } from '../../store';

const values = {
  'RepositoryPrivacy.PRIVATE': 'PRIVATE',
  'RepositoryPrivacy.PUBLIC': 'PUBLIC',
};
export const RepositoryPrivacy$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').RepositoryPrivacy).kind];
