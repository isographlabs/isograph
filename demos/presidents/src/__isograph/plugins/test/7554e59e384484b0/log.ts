import { applyDirectly } from '@isograph/runtime';

type Input = { readonly parameters: { readonly text: string } };

export const log = ({ parameters: { text } }: Input) => {
  console.log(`created ${text}`);
  return [
    applyDirectly(text),
    () => console.log(`destroyed ${text}`),
  ] as const;
};
