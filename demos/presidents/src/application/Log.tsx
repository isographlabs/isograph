import { useEffect, useRef, useSyncExternalStore } from 'react';
import {
  createGetOrCreateCache,
  noCache,
  type ResponseCache,
} from '../data-layer/fetchCache';
import { createNormalizedCache } from '../data-layer/normalizedCache';
import { clearLog, logEntries, logKindLabels, subscribeToLog } from '../log';

const caches: ReadonlyArray<{
  readonly label: string;
  readonly create: () => ResponseCache;
}> = [
  { label: 'None', create: () => noCache },
  { label: 'Get-or-create', create: createGetOrCreateCache },
  { label: 'Normalized', create: createNormalizedCache },
];

export function Log({
  setNextCache,
}: {
  readonly setNextCache: (cache: ResponseCache) => void;
}) {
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
      <header className="log-header">
        <div className="log-title">
          <h2 className="log-heading">Log</h2>
          <button
            type="button"
            className="step log-clear"
            aria-label="Clear the log"
            disabled={entries.length === 0}
            onClick={clearLog}
          >
            Clear
          </button>
        </div>
        <p className="log-about">
          Requests and the fields the runtime constructs and destroys. Nothing
          goes over the network: each request is answered from a table in memory
          after a random delay. Times are in milliseconds since the page opened.
        </p>
        <fieldset className="log-setting">
          <legend>Cache, from the next page on</legend>
          {caches.map(({ label, create }, index) => (
            <label key={label}>
              <input
                type="radio"
                name="cache"
                defaultChecked={index === 0}
                onChange={() => setNextCache(create())}
              />
              {label}
            </label>
          ))}
        </fieldset>
      </header>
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
