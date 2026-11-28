declare global {
  /**
   * Whether the engine counts its operations. The build defines it as a
   * constant, so a build that defines it as `false` drops the counting.
   */
  const PICO_COUNT: boolean;
}

/** The number of each engine operation since the last `resetEngineCounters`. */
export const engineCounters = {
  heapInserts: 0,
  heapRemoves: 0,
  heapMoves: 0,
  limitedWalks: 0,
  limitedWalkNodes: 0,
  becameNecessary: 0,
  becameUnnecessary: 0,
  heightRaises: 0,
  recomputes: 0,
  verifications: 0,
};

export function resetEngineCounters(): void {
  engineCounters.heapInserts = 0;
  engineCounters.heapRemoves = 0;
  engineCounters.heapMoves = 0;
  engineCounters.limitedWalks = 0;
  engineCounters.limitedWalkNodes = 0;
  engineCounters.becameNecessary = 0;
  engineCounters.becameUnnecessary = 0;
  engineCounters.heightRaises = 0;
  engineCounters.recomputes = 0;
  engineCounters.verifications = 0;
}
