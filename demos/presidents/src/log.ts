import type { ItemCleanupPair } from '@isograph/disposable-types';
import { createCell } from './data-layer/createCell';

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

export function logLifetime<T>(
  subject: string,
  construct: () => ItemCleanupPair<T>,
): ItemCleanupPair<T> {
  log('constructing', subject);
  const [value, cleanup] = construct();
  return [
    value,
    () => {
      log('destroying', subject);
      cleanup();
    },
  ];
}
