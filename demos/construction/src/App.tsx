import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  Suspense,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { iso } from './__isograph/iso';
import type { Component } from './component';
import { log, logEntries, logKindLabels, subscribeToLog } from './log';

// The Babel plugin replaces each call with an import of the entrypoint's
// generated file, `__isograph/Query/fields/<field>/entrypoint.ts`.
const loadHomePage = iso(`entrypoint Query.HomePage`);
const loadMountRushmorePage = iso(`entrypoint Query.MountRushmorePage`);
const loadProfilePage = iso(`entrypoint Query.ProfilePage`);
const loadChainPage = iso(`entrypoint Query.ChainPage`);

type Tab = 'Home' | 'Mount Rushmore' | 'Profile' | 'Chain';

const tabs: ReadonlyArray<Tab> = ['Home', 'Mount Rushmore', 'Profile', 'Chain'];

const initialTab: Tab = 'Home';

// Each tab has an entrypoint of its own. An entrypoint takes the Query
// record, which is backed by null, and returns its page with a cleanup.
const entrypoints: {
  readonly [T in Tab]: (record: null) => ItemCleanupPair<Component<{}>>;
} = {
  Home: loadHomePage,
  'Mount Rushmore': loadMountRushmorePage,
  Profile: loadProfilePage,
  Chain: loadChainPage,
};

type ConstructedPage = {
  readonly tab: Tab;
  readonly Page: Component<{}>;
};

export function App() {
  const [selectedTab, setSelectedTab] = useState<Tab>(initialTab);
  const [constructed, setConstructed] = useState<ConstructedPage | null>(null);

  // Writes the log entry of the tab that is selected on load. This effect is
  // declared before the one below, so on load it runs first.
  useEffect(() => {
    log('navigating', initialTab);
  }, []);

  // Constructs the entrypoint of the selected tab, after the render in which
  // the tab became selected. Construction starts the /featured-president
  // request. When another tab is selected, the cleanup runs before that tab's
  // entrypoint is constructed. It calls the cleanup of every field, which
  // cancels each request still in flight.
  useEffect(() => {
    const [Page, cleanup] = entrypoints[selectedTab](null);
    setConstructed({ tab: selectedTab, Page });
    return cleanup;
  }, [selectedTab]);

  // The entry is written here and not in the effect above, so that it comes
  // before the entries that the cleanup of the tab before it writes. The
  // button of the selected tab is disabled, so selecting it writes nothing.
  const selectTab = (tab: Tab): void => {
    log('navigating', tab);
    setSelectedTab(tab);
  };

  // In the render in which a tab becomes selected, `constructed` still holds
  // the page of the tab before it, whose fields the cleanup destroys after
  // this render. That page is not shown.
  const Page = constructed?.tab === selectedTab ? constructed.Page : null;

  return (
    <div className="app">
      <div className="page">
        <nav className="tabs">
          {tabs.map((tab) => (
            <button
              key={tab}
              type="button"
              className="tab"
              disabled={tab === selectedTab}
              onClick={() => selectTab(tab)}
            >
              {tab}
            </button>
          ))}
          <a
            className="source-link"
            href="https://github.com/isographlabs/isograph/tree/i2/demos/construction/src"
            target="_blank"
            rel="noreferrer"
          >
            Source
          </a>
        </nav>
        {/* A page never suspends: what it reads suspends inside boundaries
            of the page's own. */}
        <Suspense fallback={null}>{Page == null ? null : <Page />}</Suspense>
      </div>
      <Log />
    </div>
  );
}

// The sidebar. Its list scrolls on its own, and a new entry scrolls it to its
// end, so the newest entry is in view.
function Log() {
  const entries = useSyncExternalStore(subscribeToLog, logEntries);
  const list = useRef<HTMLOListElement>(null);
  useEffect(() => {
    const element = list.current;
    if (element != null) {
      element.scrollTop = element.scrollHeight;
    }
  }, [entries]);
  return (
    <aside className="log">
      <h2 className="log-heading">Log</h2>
      <ol className="log-entries" ref={list}>
        {entries.map((entry, index) => (
          <li key={index} className={`log-entry log-entry-${entry.kind}`}>
            <span className="log-ms">{entry.ms} ms</span>
            <span className="log-message">
              <span className="log-kind">{logKindLabels[entry.kind]}</span>{' '}
              {entry.subject}
            </span>
          </li>
        ))}
      </ol>
    </aside>
  );
}
