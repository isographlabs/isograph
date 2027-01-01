import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails => {
    checkIns(Option.None, 0)
    details: Cell* Result* Async(*await) {
      *await nicknames
      *_ favoritePhrase
    }
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data.details);
    const checkIns = useCell(data.checkIns);
    if (
      details.kind === 'Result.Err' ||
      checkIns.value?.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    if (
      details.value.kind === 'Async.Pending' ||
      checkIns.kind === 'Async.Pending'
    ) {
      return <p>Loading…</p>;
    }
    const { nicknames, favoritePhrase } = details.value.value;
    if (favoritePhrase.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    return (
      <>
        <h2>Nicknames</h2>
        <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
        <h2>Favorite phrase</h2>
        <p>{favoritePhrase.value.value ?? 'None'}</p>
        <h2>Check-ins</h2>
        <p>{checkIns.value.value.length}</p>
      </>
    );
  };
});
