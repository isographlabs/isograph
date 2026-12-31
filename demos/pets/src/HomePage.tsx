import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Root.HomePage {
    viewer {
      pets {
        id
        PetCard
      }
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const viewer = readPromise(useCell(useCell(data).viewer));
    const pets = readPromise(useCell(viewer.pets));
    return (
      <>
        <h1>My pets</h1>
        <div className="cards">
          {pets.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
      </>
    );
  };
});
