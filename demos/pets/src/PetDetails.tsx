import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails {
    nicknames
    favoritePhrase
    stats {
      when Some {
        StatsList
      }
    }
    vetVisits {
      id
      reason
    }
    checkIns(Option.Some(3), 0) {
      id
      time
      location
    }
    activities {
      ActivityEntry
    }
    potentialBestFriends {
      id
      PetCard
    }
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const pet = useCell(data);
    const nicknames = readPromise(pet.nicknames);
    const favoritePhrase = readPromise(pet.favoritePhrase);
    const { Some: stats } = readPromise(pet.stats);
    const { value: visits } = readPromise(pet.vetVisits);
    const checkIns = readPromise(pet.checkIns);
    const activities = readPromise(pet.activities);
    const friends = readPromise(pet.potentialBestFriends);
    return (
      <>
        <h2>Nicknames</h2>
        <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
        <h2>Favorite phrase</h2>
        <p>{favoritePhrase.value ?? 'None'}</p>
        <h2>Stats</h2>
        {stats == null ? <p>None</p> : <stats.StatsList />}
        <h2>Visits to the vet</h2>
        {visits == null ? (
          <p>The pet has no clinic.</p>
        ) : (
          <ul>
            {visits.map(({ id, reason }) => (
              <li key={id}>{readPromise(reason)}</li>
            ))}
          </ul>
        )}
        <h2>Latest check-ins</h2>
        <ul>
          {checkIns.map(({ id, time, location }) => (
            <li key={id}>
              {readPromise(time).split('T')[0]}: {readPromise(location)}
            </li>
          ))}
        </ul>
        <h2>Activities</h2>
        <ul>
          {activities.map(({ ActivityEntry }, index) => (
            <ActivityEntry key={index} />
          ))}
        </ul>
        <h2>Potential best friends</h2>
        <div className="cards">
          {friends.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
      </>
    );
  };
});
