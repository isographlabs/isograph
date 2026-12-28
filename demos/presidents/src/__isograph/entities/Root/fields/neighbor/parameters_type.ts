import type { Neighbor, ResponseCache, TermId } from '../../../../types';

export type Root__neighbor__parameters = {
  readonly cache: ResponseCache;
  readonly side: Neighbor;
  readonly termId: TermId;
};
