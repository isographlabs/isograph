import { useCell } from '@isograph/react';
import type { Root__HomePage__param } from './__isograph/entities/Root/fields/HomePage/param_type';
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Root.HomePage => Cell* {
    makayla: match pet("pet-1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    mimi: match pet("pet-2") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    henry: match pet("pet-3") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    tiberius: match pet("pet-4") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    kiki: match pet("pet-5") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    rezor: match pet("pet-6") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const pets = useCell(data);
    return (
      <>
        <h1>Pets</h1>
        <div className="cards">
          <Card pet={pets.makayla} />
          <Card pet={pets.mimi} />
          <Card pet={pets.henry} />
          <Card pet={pets.tiberius} />
          <Card pet={pets.kiki} />
          <Card pet={pets.rezor} />
        </div>
      </>
    );
  };
});

type Pets = ReturnType<Root__HomePage__param['data']['getUnsafe']>;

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
  const { PetCard } = pet.value.value.value;
  return <PetCard />;
}
