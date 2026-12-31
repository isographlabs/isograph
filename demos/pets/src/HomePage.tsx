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
    favoritePet {
      PetCard
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const { viewer: viewerPromise, favoritePet } = useCell(data);
    const viewer = readPromise(viewerPromise);
    const pets = readPromise(viewer.pets);
    return (
      <>
        <h1>My pets</h1>
        <div className="cards">
          {pets.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
        <h2>The favorite pet of everybody</h2>
        <div className="cards">
          <favoritePet.PetCard />
        </div>
      </>
    );
  };
});
