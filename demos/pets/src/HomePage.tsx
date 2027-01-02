import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import makaylaPlaying from './portraits/makayla-playing.jpg';

export const HomePage = iso(`
  field Root.HomePage => {
    Cell* Result* Async* petsById(
      ["pet-1", "pet-2", "pet-3", "pet-4", "pet-5", "pet-6"]
    ) {
      when Some {
        id
        PetCard
      }
    }
  }
`)(({ data }) => {
  function Cards() {
    const pets = useCell(data.petsById);
    if (pets.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    return readAsync(pets.value).map(({ Some: pet }, index) =>
      pet == null ? (
        <p key={index}>There is no pet with this ID.</p>
      ) : (
        <Suspense key={pet.id} fallback={<p>Loading…</p>}>
          <pet.PetCard />
        </Suspense>
      ),
    );
  }

  return function HomePageComponent() {
    return (
      <>
        <div className="cover">
          <h1>
            Meet the <em>pets.</em>
          </h1>
          <a className="cover-photo" href="#/pets/pet-1">
            <img
              src={makaylaPlaying}
              alt="Makayla playing outside with another dog"
            />
            <span>
              Meet Makayla <i aria-hidden="true">↗</i>
            </span>
          </a>
        </div>
        <section className="directory" aria-labelledby="directory-heading">
          <h2 id="directory-heading">Pet directory</h2>
          <div className="cards">
            <Suspense fallback={<p>Loading…</p>}>
              <Cards />
            </Suspense>
          </div>
        </section>
      </>
    );
  };
});
