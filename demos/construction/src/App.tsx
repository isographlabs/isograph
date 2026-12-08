import { Suspense, useEffect, useState, useSyncExternalStore } from 'react';
// const loadHomePage = iso(`entrypoint Query.HomePage`);
// The Babel plugin would replace the literal with this import.
import loadHomePage from './__isograph/Query/HomePage/entrypoint';
import type { Component } from './component';
import { logEntries, subscribeToLog } from './log';

export function App() {
  const [HomePage, setHomePage] = useState<Component<{}> | null>(null);

  // Constructs the entrypoint once, after the first render. Construction starts the /user request; the cleanup calls
  // every field's cleanup, which cancels any request still in flight.
  useEffect(() => {
    const [value, cleanup] = loadHomePage({});
    setHomePage(() => value);
    return cleanup;
  }, []);

  return (
    <>
      {/* HomePage never suspends; its user section, the best friend, the friends list, each friend and each
          FriendCard's image suspend inside their own boundaries. */}
      <Suspense fallback={null}>
        {HomePage == null ? null : <HomePage />}
      </Suspense>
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
