export const NumberTooLarge = iso(`
  field Type.Name {
    args(arg1: 99999999999999999999)
  }
`)();
