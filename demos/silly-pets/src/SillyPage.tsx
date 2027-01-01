import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const SillyPage = iso(`
  field Root.SillyPage => {
    silly {
      uppercase
    }
    sillyPet {
      name
      shout
      birthday
      bring<String>("a ball")
      greeting
      Wish
      Cell* toys {
        first
        second
      }
    }
    log("Silly pets")
  }
`)(({ data }) => {
  const { silly, sillyPet } = data;
  return function SillyPageComponent() {
    const toys = useCell(sillyPet.toys);
    return (
      <main>
        <p>{silly.uppercase}</p>
        <p>
          {sillyPet.greeting} {sillyPet.shout} <sillyPet.Wish />, brings{' '}
          {sillyPet.bring} and hides {toys.first} and {toys.second}.{' '}
          {sillyPet.name} was born in {sillyPet.birthday.value?.getFullYear()}.
        </p>
      </main>
    );
  };
});
