import type { ArgumentName } from '@isograph/runtime';
import type { ConvertInput } from '../../store';
import { inputObject } from '../../inputObject';
import { OrderDirection$input } from '../../entities/OrderDirection/input';
import { RepositoryOrderField$input } from '../../entities/RepositoryOrderField/input';

export const RepositoryOrder$input: ConvertInput = (value) =>
  inputObject(value, [{ name: 'direction' as ArgumentName, convert: OrderDirection$input }, { name: 'field' as ArgumentName, convert: RepositoryOrderField$input }]);
