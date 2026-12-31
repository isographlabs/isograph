import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { readPromise } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import { iso } from './__isograph/iso';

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
    const { state: PetDetails, setState } =
      useUpdatableDisposableState<() => ReactNode>();
    if (pet == null) {
      return <p>There is no pet with this ID.</p>;
    }
    return (
      <>
        <pet.PetCard />
        {PetDetails === UNASSIGNED_STATE ? (
          <button type="button" onClick={() => setState(pet.loadDetails())}>
            Show more
          </button>
        ) : (
          <Suspense fallback={<p>Loading…</p>}>
            <PetDetails />
          </Suspense>
        )}
      </>
    );
  };
});
