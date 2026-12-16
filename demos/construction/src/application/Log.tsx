import { useEffect, useRef, useSyncExternalStore } from 'react';
import { clearLog, logEntries, logKindLabels, subscribeToLog } from '../log';

// The sidebar. Its list scrolls on its own, and a new entry scrolls it to
// its end, so the newest entry is in view.
export function Log() {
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
          <h2 className="log-heading">The Courier’s Log</h2>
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
          What the runtime does behind the page, as it happens. Times are in
          milliseconds since the page opened.
        </p>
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
