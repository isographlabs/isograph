// An edit of this file mounts the page again. Fast Refresh would otherwise run
// the cleanup of the page and keep showing it.
// @refresh reset
import { Suspense, useEffect, useState } from 'react';
import { iso } from './__isograph/iso';
import type { GraphQLFetch } from './__isograph/plugins/graphql/fetch';
import { createGraphQLStore } from './__isograph/plugins/graphql/store';
import { ErrorBoundary } from './ErrorBoundary';

const graphqlStore = createGraphQLStore();

const graphqlFetch: GraphQLFetch = async (query, variables) => {
  const response = await fetch('/graphql', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ query, variables }),
  });
  return response.json();
};

function load(petId: string | undefined) {
  return petId == null
    ? iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch })
    : iso(`fn(id: String) => PetPage(id)`)(
        { graphqlStore, graphqlFetch },
        petId,
      );
}

/** `#/pets/pet-1` is the page of a pet. Each other address is the home page. */
function loadAddress() {
  const { hash } = window.location;
  const [Page, cleanup] = load(/^#\/pets\/(.+)$/.exec(hash)?.[1]);
  return { hash, Page, cleanup };
}

const initial = loadAddress();

export function App() {
  const [{ hash, Page, cleanup }, setLoaded] = useState(initial);

  useEffect(() => cleanup, [cleanup]);
  useEffect(() => {
    window.onhashchange = () => setLoaded(loadAddress());
  }, []);

  return (
    <>
      <header>
        <a href="#/">Pets</a>
      </header>
      <main>
        <ErrorBoundary key={hash}>
          <Suspense fallback={<p>Loading…</p>}>
            <Page />
          </Suspense>
        </ErrorBoundary>
      </main>
    </>
  );
}
