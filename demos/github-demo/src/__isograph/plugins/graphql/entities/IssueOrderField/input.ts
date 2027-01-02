import type { ConvertInput } from '../../store';

const values = {
  'IssueOrderField.COMMENTS': 'COMMENTS',
  'IssueOrderField.CREATED_AT': 'CREATED_AT',
  'IssueOrderField.UPDATED_AT': 'UPDATED_AT',
};
export const IssueOrderField$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').IssueOrderField).kind];
