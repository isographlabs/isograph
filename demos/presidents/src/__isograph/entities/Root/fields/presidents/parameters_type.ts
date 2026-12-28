import type { PresidentId, ResponseCache } from '../../../../types';

export type Root__presidents__parameters = {
  readonly cache: ResponseCache;
  readonly ids: ReadonlyArray<PresidentId>;
};
