import { iso } from './__isograph/iso';

export const Wish = iso(`
  field SillyPet.Wish => SillyMood* {
    name
    mood {
      wants
    }
  }
`)(({ data }) => {
  return function WishComponent() {
    if (data.kind === 'SillyMood.Happy') {
      return <>The pet wants nothing</>;
    }
    const { name, mood } = data.value;
    return (
      <>
        {name} wants {mood.wants}
      </>
    );
  };
});
