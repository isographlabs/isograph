import type { Cursor, Option, ResponseCache } from '../../../../types';

export type Root__presidentsConnection__parameters = {
  readonly after: Option<Cursor>;
  readonly cache: ResponseCache;
  readonly first: number;
};
