import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const StatsList = iso(`
  field PetStats.StatsList {
    cuteness
    intelligence
  }
`)(({ data }) => {
  return function StatsListComponent() {
    const stats = useCell(data);
    const cuteness = readPromise(useCell(stats.cuteness));
    const intelligence = readPromise(useCell(stats.intelligence));
    return (
      <p>
        Cuteness: {cuteness}, intelligence: {intelligence}
      </p>
    );
  };
});
