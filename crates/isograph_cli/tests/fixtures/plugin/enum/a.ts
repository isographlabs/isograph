iso(`
  enum Mood {
    Happy
    Hungry(Food)
    With(Option<Food>)
    Among(Array<Food>)
    Sleepy(Degree)
    Called(Name)
  }
`);
iso(`enum Degree { Little, Very }`);
iso(`enum Nothing {}`);
iso(`struct Food { name: String }`);
iso(`struct Name(String)`);
export const mood = iso(`field Root.mood to Mood`)(read);
export const show = iso(`field Root.show(mood: Mood)`)(read);
export const text = iso(`field Mood.text`)(read);
export const count = iso(`field<T> Array<T>.count`)(read);
