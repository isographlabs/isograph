import type { ConvertInput } from '../../store';

const values = {
  'RepositoryVisibility.INTERNAL': 'INTERNAL',
  'RepositoryVisibility.PRIVATE': 'PRIVATE',
  'RepositoryVisibility.PUBLIC': 'PUBLIC',
};
export const RepositoryVisibility$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').RepositoryVisibility).kind];
