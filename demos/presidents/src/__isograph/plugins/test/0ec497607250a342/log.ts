type Input = {
  readonly self: { readonly id?: unknown } | null;
  readonly parameters: { readonly text: string };
};

export const log = ({ self, parameters: { text } }: Input) => {
  const subject = self?.id == null ? text : `${text} ${self.id}`;
  console.log(`created ${subject}`);
  return [text, () => console.log(`destroyed ${subject}`)] as const;
};
