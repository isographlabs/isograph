import type { ArgumentName } from '@isograph/runtime';
import type { ConvertInput } from '../../store';
import { inputObject } from '../../inputObject';
import { IssueCommentOrderField$input } from '../../entities/IssueCommentOrderField/input';
import { OrderDirection$input } from '../../entities/OrderDirection/input';

export const IssueCommentOrder$input: ConvertInput = (value) =>
  inputObject(value, [{ name: 'direction' as ArgumentName, convert: OrderDirection$input }, { name: 'field' as ArgumentName, convert: IssueCommentOrderField$input }]);
