export const json = ({
  self,
}: {
  readonly self: unknown;
}): string | undefined => JSON.stringify(self);
