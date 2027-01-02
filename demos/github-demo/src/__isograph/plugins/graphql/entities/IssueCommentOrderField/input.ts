import type { ConvertInput } from '../../store';

const values = {
  'IssueCommentOrderField.UPDATED_AT': 'UPDATED_AT',
};
export const IssueCommentOrderField$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').IssueCommentOrderField).kind];
