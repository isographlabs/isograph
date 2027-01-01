export const Page = iso(`
  field Root.Page(voice: Voice) => {
    voice { play }
    hear(voice)
    boxed { get }
  }
`)(read);
export const Voices = iso(`field Voice.Louder(other: Voice)`)(read);
iso(`fn(voice: Voice) => Page(voice)`);
