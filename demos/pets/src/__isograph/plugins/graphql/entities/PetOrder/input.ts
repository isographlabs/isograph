import type { ConvertInput } from '../../store';

const values = {
  'PetOrder.AGE': 'AGE',
  'PetOrder.NAME': 'NAME',
};
export const PetOrder$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').PetOrder).kind];
