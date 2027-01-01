import { useCell } from '@isograph/react';
import type { Root__HomePage__param } from './__isograph/entities/Root/fields/HomePage/param_type';
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Root.HomePage => {
    makayla: Cell* Async* Result* Option* {
      pet("pet-1") {
        PetCard
      }
    }
    mimi: Cell* Async* Result* Option* {
      pet("pet-2") {
        PetCard
      }
    }
    henry: Cell* Async* Result* Option* {
      pet("pet-3") {
        PetCard
      }
    }
    tiberius: Cell* Async* Result* Option* {
      pet("pet-4") {
        PetCard
      }
    }
    kiki: Cell* Async* Result* Option* {
      pet("pet-5") {
        PetCard
      }
    }
    rezor: Cell* Async* Result* Option* {
      pet("pet-6") {
        PetCard
      }
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    return (
      <>
        <h1>Pets</h1>
        <div className="cards">
          <Card pet={data.makayla} />
          <Card pet={data.mimi} />
          <Card pet={data.henry} />
          <Card pet={data.tiberius} />
          <Card pet={data.kiki} />
          <Card pet={data.rezor} />
        </div>
      </>
    );
  };
});

type Pets = Root__HomePage__param['data'];

function Card({ pet: cell }: { readonly pet: Pets[keyof Pets] }) {
  const pet = useCell(cell);
  if (pet.kind === 'Async.Pending') {
    return <p>Loading…</p>;
  }
  if (pet.value.kind === 'Result.Err') {
    return <p>The request failed. Does the server run at port 4100?</p>;
  }
  if (pet.value.value.kind === 'Option.None') {
    return <p>There is no pet with this ID.</p>;
  }
  const { PetCard } = pet.value.value.value.pet;
  return <PetCard />;
}
