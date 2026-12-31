import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetDetails = iso(`
  field Pet.PetDetails {
    nicknames
    favoritePhrase
    potentialBestFriends {
      id
      PetCard
    }
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const pet = useCell(data);
    const nicknames = readPromise(useCell(pet.nicknames));
    const favoritePhrase = readPromise(useCell(pet.favoritePhrase));
    const friends = readPromise(useCell(pet.potentialBestFriends));
    return (
      <>
        <h2>Nicknames</h2>
        <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
        <h2>Favorite phrase</h2>
        <p>{favoritePhrase.value ?? 'None'}</p>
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
