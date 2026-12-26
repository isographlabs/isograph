import { useCell } from '@isograph/react';
import { useEffect, useRef, useSyncExternalStore } from 'react';
import {
  fetchCacheEnabled,
  setFetchCacheEnabled,
} from '../data-layer/fetchCache';
import {
  createKeepingEnvironment,
  environment,
  noopEnvironment,
} from '../environment';
import { clearLog, logEntries, logKindLabels, subscribeToLog } from '../log';

export function Log() {
  const entries = useSyncExternalStore(subscribeToLog, logEntries);
  const cacheEnabled = useCell(fetchCacheEnabled);
  const keepsUnused = useCell(environment) !== noopEnvironment;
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
        <label className="log-setting">
          <input
            type="checkbox"
            checked={cacheEnabled}
            onChange={(event) => setFetchCacheEnabled(event.target.checked)}
          />
          Keep responses in a fetch cache
        </label>
        <label className="log-setting">
          <input
            type="checkbox"
            checked={keepsUnused}
            onChange={(event) =>
              environment.set(
                event.target.checked
                  ? createKeepingEnvironment()
                  : noopEnvironment,
              )
            }
          />
          Keep what a page constructed for 30 seconds
        </label>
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
