import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';
import { ShowMore } from './ShowMore';

export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* Result* Async* Option* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    if (page.value.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (page.value.value.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { PetCard, loadDetails } = page.value.value.value.pet;
    return (
      <>
        <nav className="profile-nav" aria-label="Breadcrumb">
          <a className="back" href="#/">
            All pets
          </a>
          <span aria-current="page">Pet profile</span>
        </nav>
        <article className="profile">
          <div role="heading" aria-level={1}>
            <PetCard />
          </div>
          <div aria-live="polite">
            <ShowMore load={loadDetails} />
          </div>
        </article>
      </>
    );
  };
});
