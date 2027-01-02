import type { ConvertInput } from '../../store';

const values = {
  'OrderDirection.ASC': 'ASC',
  'OrderDirection.DESC': 'DESC',
};
export const OrderDirection$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').OrderDirection).kind];
