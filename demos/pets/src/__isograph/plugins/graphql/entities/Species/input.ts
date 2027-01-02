import type { ConvertInput } from '../../store';

const values = {
  'Species.CAT': 'CAT',
  'Species.DOG': 'DOG',
};
export const Species$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').Species).kind];
