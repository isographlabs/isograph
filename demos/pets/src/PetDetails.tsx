import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data);
    if (details.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (details.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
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
      </>
    );
  };
});
