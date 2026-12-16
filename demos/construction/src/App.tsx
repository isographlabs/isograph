import { Suspense, useEffect, useState, useSyncExternalStore } from 'react';
import { iso } from './__isograph/iso';
import type { Component } from './component';
import { logEntries, subscribeToLog } from './log';

// The Babel plugin replaces this call with an import of `__isograph/Query/fields/HomePage/entrypoint.ts`.
const loadHomePage = iso(`entrypoint Query.HomePage`);

export function App() {
  const [HomePage, setHomePage] = useState<Component<{}> | null>(null);

  // Constructs the entrypoint once, after the first render. Construction starts the /user request; the cleanup calls
  // every field's cleanup, which cancels any request still in flight.
  useEffect(() => {
    // The entrypoint takes the Query record, which is backed by null.
    const [value, cleanup] = loadHomePage(null);
    setHomePage(() => value);
    return cleanup;
  }, []);

  return (
    <>
      {/* HomePage never suspends; Header's email and HomePage's name suspend inside their own boundaries. */}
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
