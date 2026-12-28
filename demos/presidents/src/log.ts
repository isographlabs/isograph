import { createCell } from './data-layer/cell';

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

export const logEntries = createCell<ReadonlyArray<LogEntry>>([]);

export function log(kind: LogKind, subject: string): void {
  const ms = Math.round(performance.now() - start);
  console.log(`[${ms} ms] ${logKindLabels[kind]} ${subject}`);
  logEntries.set([...logEntries.getUnsafe(), { ms, kind, subject }]);
}
