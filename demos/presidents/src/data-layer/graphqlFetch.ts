import type { GraphQLFetch } from '../__isograph/types';
import { fetchDisposable } from './fakeEndpoint';

export const graphqlFetch: GraphQLFetch = (text, variables) => {
  const [{ promise }] = fetchDisposable(
    `/graphql?query=${text}&variables=${JSON.stringify(variables)}`,
  );
  return promise;
};
