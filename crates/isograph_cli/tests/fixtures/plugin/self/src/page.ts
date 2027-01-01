// The function receives the ID, the record, the variant, the value or nothing.
export const Page = iso(`
  field Root.Page => {
    root
    identified { onIdentified, onEvery }
    record { onRecord, onEvery }
    mood { onMood, onEvery }
    wrapper { onWrapper, onEvery }
    voice { onVoice, onEvery }
    text { onString, onEvery }
    list { onEvery }
    onEvery
  }
`)(read);
iso(`fn() => Page`);
