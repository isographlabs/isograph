import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import type { Root__HomePage__param } from './__isograph/entities/Root/fields/HomePage/param_type';
import { iso } from './__isograph/iso';
import makaylaPlaying from './portraits/makayla-playing.jpg';

export const HomePage = iso(`
  field Root.HomePage => Cell* {
    makayla: Result* Async* Option* pet("pet-1") {
      PetCard
    }
    mimi: Result* Async* Option* pet("pet-2") {
      PetCard
    }
    henry: Result* Async* Option* pet("pet-3") {
      PetCard
    }
    tiberius: Result* Async* Option* pet("pet-4") {
      PetCard
    }
    kiki: Result* Async* Option* pet("pet-5") {
      PetCard
    }
    rezor: Result* Async* Option* pet("pet-6") {
      PetCard
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const { makayla, mimi, henry, tiberius, kiki, rezor } = useCell(data);
    const pets = [makayla, mimi, henry, tiberius, kiki, rezor];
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
            {pets.map((pet, index) => (
              <Suspense key={index} fallback={<p>Loading…</p>}>
                <Card pet={pet} />
              </Suspense>
            ))}
          </div>
        </section>
      </>
    );
  };
});

type Pets = ReturnType<Root__HomePage__param['data']['getUnsafe']>;

function Card({ pet }: { readonly pet: Pets[keyof Pets] }) {
  if (pet.kind === 'Result.Err') {
    return <p>The request failed. Does the server run at port 4100?</p>;
  }
  const loadedPet = readAsync(pet.value);
  if (loadedPet.kind === 'Option.None') {
    return <p>There is no pet with this ID.</p>;
  }
  const { PetCard } = loadedPet.value;
  return <PetCard />;
}
