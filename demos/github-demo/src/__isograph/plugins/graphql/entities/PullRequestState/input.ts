import type { ConvertInput } from '../../store';

const values = {
  'PullRequestState.CLOSED': 'CLOSED',
  'PullRequestState.MERGED': 'MERGED',
  'PullRequestState.OPEN': 'OPEN',
};
export const PullRequestState$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').PullRequestState).kind];
