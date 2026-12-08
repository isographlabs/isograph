// Mirrors demos/construction/src/log.ts. Listeners receive each new entry, and main.ts subscribes before anything logs,
// so the log keeps no list of past entries.
// The demo's log: fetchDisposable and the fields write to it, and main.ts shows it under the page. Each entry is
// stamped with the milliseconds since this module was evaluated, which is when the app's script started.
export type LogEntry = { readonly ms: number; readonly message: string };

const start = performance.now();
const listeners = new Set<(entry: LogEntry) => void>();

export function log(message: string): void {
  const ms = Math.round(performance.now() - start);
  console.log(`[${ms} ms] ${message}`);
  const entry = { ms, message };
  for (const listener of listeners) {
    listener(entry);
  }
}

export function subscribeToLog(listener: (entry: LogEntry) => void): void {
  listeners.add(listener);
}
