import { createNoopStore, type Environment } from '@isograph/runtime';

export const environment: Environment = { store: createNoopStore() };
