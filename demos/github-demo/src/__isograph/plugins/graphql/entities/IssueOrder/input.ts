import type { ArgumentName } from '@isograph/runtime';
import type { ConvertInput } from '../../store';
import { inputObject } from '../../inputObject';
import { IssueOrderField$input } from '../../entities/IssueOrderField/input';
import { OrderDirection$input } from '../../entities/OrderDirection/input';

export const IssueOrder$input: ConvertInput = (value) =>
  inputObject(value, [{ name: 'direction' as ArgumentName, convert: OrderDirection$input }, { name: 'field' as ArgumentName, convert: IssueOrderField$input }]);
