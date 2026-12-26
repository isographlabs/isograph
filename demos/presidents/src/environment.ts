import { createNoopStore, type Environment } from '@isograph/runtime';
import { createCell } from './data-layer/cell';

export const noopEnvironment: Environment = { store: createNoopStore() };

/** The environment of the next page that is opened. */
export const environment = createCell(noopEnvironment);
