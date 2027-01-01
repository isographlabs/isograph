import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import { ShowMore } from './ShowMore';

export const PetPage = iso(`
  field Root.PetPage(id: String) {
    pet(id) {
      when Some {
        PetCard
        loadDetails: fn() => PetDetails
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const { Some: pet } = readPromise(useCell(useCell(data).pet));
    if (pet == null) {
      return <p>There is no pet with this ID.</p>;
    }
    return (
      <>
        <pet.PetCard />
        <ShowMore load={pet.loadDetails} />
      </>
    );
  };
});
