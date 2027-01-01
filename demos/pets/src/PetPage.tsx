import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';
import { ShowMore } from './ShowMore';

export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            loadDetails: fn() => PetDetails
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const pet = useCell(useCell(data).pet);
    if (pet.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (pet.value.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    if (pet.value.value.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { PetCard, loadDetails } = pet.value.value.value;
    return (
      <>
        <PetCard />
        <ShowMore load={loadDetails} />
      </>
    );
  };
});
