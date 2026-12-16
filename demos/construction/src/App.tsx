import type { ItemCleanupPair } from '@isograph/disposable-types';
import { Suspense, useEffect, useState, useSyncExternalStore } from 'react';
import { iso } from './__isograph/iso';
import type { Component } from './component';
import { logEntries, subscribeToLog } from './log';

// The Babel plugin replaces each call with an import of the entrypoint's
// generated file, `__isograph/Query/fields/<field>/entrypoint.ts`.
const loadHomePage = iso(`entrypoint Query.HomePage`);
const loadFriendsPage = iso(`entrypoint Query.FriendsPage`);
const loadProfilePage = iso(`entrypoint Query.ProfilePage`);

type Tab = 'Home' | 'Friends' | 'Profile';

const tabs: ReadonlyArray<Tab> = ['Home', 'Friends', 'Profile'];

// Each tab has an entrypoint of its own. An entrypoint takes the Query
// record, which is backed by null, and returns its page with a cleanup.
const entrypoints: {
  readonly [T in Tab]: (record: null) => ItemCleanupPair<Component<{}>>;
} = {
  Home: loadHomePage,
  Friends: loadFriendsPage,
  Profile: loadProfilePage,
};

type ConstructedPage = {
  readonly tab: Tab;
  readonly Page: Component<{}>;
};

export function App() {
  const [selectedTab, setSelectedTab] = useState<Tab>('Home');
  const [constructed, setConstructed] = useState<ConstructedPage | null>(null);

  // Constructs the entrypoint of the selected tab, after the render in which
  // the tab became selected. Construction starts the /user request. When
  // another tab is selected, the cleanup runs before that tab's entrypoint is
  // constructed. It calls the cleanup of every field, which cancels each
  // request still in flight.
  useEffect(() => {
    const [Page, cleanup] = entrypoints[selectedTab](null);
    setConstructed({ tab: selectedTab, Page });
    return cleanup;
  }, [selectedTab]);

  // In the render in which a tab becomes selected, `constructed` still holds
  // the page of the tab before it, whose fields the cleanup destroys after
  // this render. That page is not shown.
  const Page = constructed?.tab === selectedTab ? constructed.Page : null;

  return (
    <>
      <nav>
        {tabs.map((tab) => (
          <button
            key={tab}
            type="button"
            disabled={tab === selectedTab}
            onClick={() => setSelectedTab(tab)}
          >
            {tab}
          </button>
        ))}
      </nav>
      {/* A page never suspends: what it reads suspends inside boundaries of
          the page's own. */}
      <Suspense fallback={null}>{Page == null ? null : <Page />}</Suspense>
      <Log />
    </>
  );
}

function Log() {
  const entries = useSyncExternalStore(subscribeToLog, logEntries);
  return (
    <ul>
      {entries.map((entry, index) => (
        <li key={index}>
          <code>{entry.ms} ms</code> {entry.message}
        </li>
      ))}
    </ul>
  );
}
