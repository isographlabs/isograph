import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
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
  function Profile() {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    const loadedPage = readAsync(page.value);
    if (loadedPage.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { PetCard, loadDetails } = loadedPage.value.pet;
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
            <Suspense fallback={<p>Loading…</p>}>
              <PetCard />
            </Suspense>
          </div>
          <div aria-live="polite">
            <ShowMore load={loadDetails} />
          </div>
        </article>
      </>
    );
  }

  return function PetPageComponent() {
    return (
      <Suspense fallback={<p>Loading…</p>}>
        <Profile />
      </Suspense>
    );
  };
});
