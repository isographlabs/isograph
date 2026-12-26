import {
  createGetOrCreateStore,
  createNoopStore,
  type Environment,
} from '@isograph/runtime';
import { createCell } from './data-layer/cell';

export const noopEnvironment: Environment = { store: createNoopStore() };

export const createKeepingEnvironment = (): Environment => ({
  store: createGetOrCreateStore({ keepUnusedForMs: 30_000 }),
});

/** The environment of the page that opens next. */
export const environment = createCell(noopEnvironment);
