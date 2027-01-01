import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Result* Async(*await) {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data);
    if (details.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    if (details.value.kind === 'Async.Pending') {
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
      </>
    );
  };
});
