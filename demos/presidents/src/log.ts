// Each entry is stamped with the milliseconds since this module was
// evaluated.
export type LogKind =
  | 'navigating'
  | 'request-start'
  | 'request-end'
  | 'request-cached'
  | 'request-cancelled'
  | 'request-failed'
  | 'constructing'
  | 'destroying';

export type LogEntry = {
  readonly ms: number;
  readonly kind: LogKind;
  // What the entry is about: a view, the URL of a request or a field.
  readonly subject: string;
};

export const logKindLabels: { readonly [K in LogKind]: string } = {
  navigating: 'navigating to',
  'request-start': 'request start',
  'request-end': 'request end',
  'request-cached': 'answered from cache',
  'request-cancelled': 'request cancelled',
  'request-failed': 'request failed',
  constructing: 'constructing',
  destroying: 'destroying',
};

const start = performance.now();
let entries: ReadonlyArray<LogEntry> = [];
const listeners = new Set<() => void>();

export function log(kind: LogKind, subject: string): void {
  const ms = Math.round(performance.now() - start);
  console.log(`[${ms} ms] ${logKindLabels[kind]} ${subject}`);
  // A new array on every entry: useSyncExternalStore compares snapshots by
  // identity.
  entries = [...entries, { ms, kind, subject }];
  callListeners();
}

export function clearLog(): void {
  entries = [];
  callListeners();
}

function callListeners(): void {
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
