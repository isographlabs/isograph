// An edit of this file mounts the page again. Fast Refresh would otherwise run
// the cleanup of the page and keep showing it.
// @refresh reset
import { useEffect, useState } from 'react';
import { iso } from './__isograph/iso';
import type { GraphQLFetch } from './__isograph/plugins/graphql/fetch';
import { createGraphQLStore } from './__isograph/plugins/graphql/store';
import paw from './pets-paw.svg';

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

function loadAddress() {
  const petId = /^#\/pets\/(.+)$/.exec(window.location.hash)?.[1];
  const [Page, cleanup] = load(petId);
  return { Page, cleanup };
}

const initial = loadAddress();

export function App() {
  const [{ Page, cleanup }, setLoaded] = useState(initial);

  useEffect(() => cleanup, [cleanup]);
  useEffect(() => {
    window.onhashchange = () => setLoaded(loadAddress());
  }, []);

  return (
    <>
      <header>
        <a href="#/">
          <img src={paw} alt="" width="36" height="36" />
          Pets
        </a>
        <span>Isograph GraphQL demo</span>
      </header>
      <main>
        <Page />
      </main>
    </>
  );
}
