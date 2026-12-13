export const ValidArgs = iso(`
  field Type.Name {
    args(arg1: [1, 2, 3], arg2: ["a", $b], arg3: [[1], []], arg4: [{ key: true }])
  }
`)();
