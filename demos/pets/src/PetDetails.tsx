import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

// These forms change nothing yet. Later, `Cell*` and `Result*` remove these
// layers from each field, `*await` removes the `Async` of `nicknames`, and
// `*_` keeps the `Async` of `favoritePhrase`.
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const pet = useCell(data);
    const nicknames = useCell(pet.nicknames);
    const favoritePhrase = useCell(pet.favoritePhrase);
    if (
      nicknames.kind === 'Async.Pending' ||
      favoritePhrase.kind === 'Async.Pending'
    ) {
      return <p>Loading…</p>;
    }
    if (
      nicknames.value.kind === 'Result.Err' ||
      favoritePhrase.value.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    return (
      <>
        <h2>Nicknames</h2>
        <p>
          {nicknames.value.value.length === 0
            ? 'None'
            : nicknames.value.value.join(', ')}
        </p>
        <h2>Favorite phrase</h2>
        <p>{favoritePhrase.value.value.value ?? 'None'}</p>
      </>
    );
  };
});
