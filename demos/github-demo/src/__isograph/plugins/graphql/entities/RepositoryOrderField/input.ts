import type { ConvertInput } from '../../store';

const values = {
  'RepositoryOrderField.CREATED_AT': 'CREATED_AT',
  'RepositoryOrderField.NAME': 'NAME',
  'RepositoryOrderField.PUSHED_AT': 'PUSHED_AT',
  'RepositoryOrderField.STARGAZERS': 'STARGAZERS',
  'RepositoryOrderField.UPDATED_AT': 'UPDATED_AT',
};
export const RepositoryOrderField$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').RepositoryOrderField).kind];
