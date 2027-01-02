import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails => {
    checkIns(Option.None, 0)
    owners
    details: Cell* Result* Async(*await) {
      *await nicknames
      *_ favoritePhrase
      match *await stats {
        None => {}
        Some => {
          *await cuteness
        }
      }
      *await potentialBestFriends {
        id
        PetCard
      }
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
    const { nicknames, favoritePhrase, stats, potentialBestFriends, root } =
      readAsync(details.value);
    const loadedCheckIns = readAsync(checkIns);
    const loadedOwners = readAsync(owners);
    if (
      loadedCheckIns.kind === 'Result.Err' ||
      loadedOwners.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    return (
      <>
        <p>
          {loadedOwners.value.some(({ id }) => id === root.viewer.id)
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
            <p>
              {favoritePhrase.kind === 'Async.Pending'
                ? 'Loading…'
                : (favoritePhrase.value.value ?? 'None')}
            </p>
          </div>
          <div>
            <h2>Cuteness</h2>
            <p>
              {stats.kind === 'Option.None'
                ? 'Not measured'
                : `${stats.value.cuteness} of 100`}
            </p>
          </div>
          <div>
            <h2>Check-ins</h2>
            <p>{loadedCheckIns.value.length}</p>
          </div>
        </div>
        <h2>Potential best friends</h2>
        <div className="cards">
          {potentialBestFriends.map(({ id, PetCard }) => (
            <Suspense key={id} fallback={<p>Loading…</p>}>
              <PetCard />
            </Suspense>
          ))}
        </div>
      </>
    );
  };
});
