declare const infalliblePromiseBrand: unique symbol;

export type InfalliblePromise<T> = Promise<T> & {
  readonly [infalliblePromiseBrand]: true;
};
