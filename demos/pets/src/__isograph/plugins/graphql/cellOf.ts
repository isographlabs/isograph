import type { GraphQLStore } from './store';

export type Input = {
  readonly self: string | null;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: string]: unknown;
  };
};

export const cellOf = (
  type: string,
  field: string,
  { self, parameters: { graphqlStore, ...args } }: Input,
) => graphqlStore.cell(type, self, field, args);
