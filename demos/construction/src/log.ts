// The demo's log: fetchDisposable and the fields write to it, and the app shows it under the page. Each entry is
// stamped with the milliseconds since this module was evaluated, which is when the app's script started.
export type LogEntry = { readonly ms: number; readonly message: string };

const start = performance.now();
let entries: ReadonlyArray<LogEntry> = [];
const listeners = new Set<() => void>();

export function log(message: string): void {
  const ms = Math.round(performance.now() - start);
  console.log(`[${ms} ms] ${message}`);
  // A new array on every entry: useSyncExternalStore compares snapshots by identity.
  entries = [...entries, { ms, message }];
  for (const listener of listeners) {
    listener();
  }
}

export function subscribeToLog(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function logEntries(): ReadonlyArray<LogEntry> {
  return entries;
}
