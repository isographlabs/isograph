export function incrementUpdateCount(): void {
  updateCount += 1;
}

/**
 * Counts outermost updates that reach the end of write processing. Cleanup
 * uses this count to age queue entries.
 */
export let updateCount = 0;
