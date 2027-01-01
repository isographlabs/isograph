import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails => {
    checkIns(Option.None, 0)
    owners
    details: Cell* Result* Async(*await) {
      *await nicknames
      *_ favoritePhrase
      root {
        *await viewer {
          id
        }
      }
    }
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data.details);
    const checkIns = useCell(data.checkIns);
    const owners = useCell(data.owners);
    if (details.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    if (
      details.value.kind === 'Async.Pending' ||
      checkIns.kind === 'Async.Pending' ||
      owners.kind === 'Async.Pending'
    ) {
      return <p>Loading…</p>;
    }
    if (
      checkIns.value.kind === 'Result.Err' ||
      owners.value.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    const { nicknames, favoritePhrase, root } = details.value.value;
    if (favoritePhrase.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    return (
      <>
        <p>
          {owners.value.value.some(({ id }) => id === root.viewer.id)
            ? 'You own this pet.'
            : 'You do not own this pet.'}
        </p>
        <div className="facts">
          <div>
            <h2>Nicknames</h2>
            <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
          </div>
          <div>
            <h2>Favorite phrase</h2>
            <p>{favoritePhrase.value.value ?? 'None'}</p>
          </div>
          <div>
            <h2>Check-ins</h2>
            <p>{checkIns.value.value.length}</p>
          </div>
        </div>
      </>
    );
  };
});
