let batchDepth = 0;

export function enterWriteBatch(): void {
  batchDepth += 1;
}

/** Returns the number of batches that are still open. */
export function leaveWriteBatch(): number {
  if (batchDepth === 0) {
    throw new Error('No write batch is open.');
  }
  batchDepth -= 1;
  return batchDepth;
}

export function isWriteBatchOpen(): boolean {
  return batchDepth > 0;
}

export function assertNoWriteBatch(): void {
  if (batchDepth > 0) {
    throw new Error('A node cannot be read or retained in a write batch.');
  }
}
