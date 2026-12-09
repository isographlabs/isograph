// The OrderLine entity and its fields: the iso literals the user writes, converted by hand. Each literal sits in a
// comment directly above the code it turns into. Order.lines' map runs the selection set written under it once per line
// of the order, on that line's record. `logged` logs each constructor and destructor call; `log` logs each computed value.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatUsd } from './money.ts';
import {
  applyDirectly,
  type Mappable,
  mapPromiseWrapper,
} from './promiseHelpers.ts';

export type ProductJson = { readonly unitPriceCents: number };

// An OrderLine record's backing data is what the order says about the line, and the /products/:id fetch that
// Order.lines started for it. Converted by hand, the literal is a declaration with no run-time value, like the entities
// in Order.ts.
// export const OrderLine = iso(`entity OrderLine`)<{ readonly productId: string; readonly quantity: number; readonly product: PromiseWrapper<ProductJson> }>();
export declare const OrderLine: {
  readonly productId: string;
  readonly quantity: number;
  readonly product: PromiseWrapper<ProductJson>;
};

// A scalar that is known at construction: its value is a number, not a PromiseWrapper, and its map is `applyDirectly`.

// export const quantity = iso(`
//   field OrderLine.quantity
// `)(({
//   self,
// }: {
//   readonly self: typeof OrderLine;
// }): ItemCleanupPair<Mappable<number, number>> =>
//   logged(`OrderLine.quantity [${self.productId}]`, () => [
//     { value: self.quantity, map: applyDirectly },
//     () => {},
//   ]));
export const quantity = ({
  self,
}: {
  readonly self: typeof OrderLine;
}): ItemCleanupPair<Mappable<number, number>> =>
  logged(`OrderLine.quantity [${self.productId}]`, () => [
    { value: self.quantity, map: applyDirectly },
    () => {},
  ]);

// export const unitPrice = iso(`
//   field OrderLine.unitPrice
// `)(({
//   self,
// }: {
//   readonly self: typeof OrderLine;
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged(`OrderLine.unitPrice [${self.productId}]`, () => [
//     {
//       value: mapPromiseWrapper(
//         self.product,
//         (product) => product.unitPriceCents,
//       ),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const unitPrice = ({
  self,
}: {
  readonly self: typeof OrderLine;
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged(`OrderLine.unitPrice [${self.productId}]`, () => [
    {
      value: mapPromiseWrapper(
        self.product,
        (product) => product.unitPriceCents,
      ),
      map: mapPromiseWrapper,
    },
    () => {},
  ]);

// The product of the two is computed once, when the price arrives, not when the value is read.

// export const lineTotal = iso(`
//   field OrderLine.lineTotal {
//     unitPrice
//     quantity
//   }
// `)(({
//   data,
//   self,
// }: {
//   readonly data: {
//     readonly unitPrice: PromiseWrapper<number>;
//     readonly quantity: number;
//   };
//   readonly self: typeof OrderLine;
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged(`OrderLine.lineTotal [${self.productId}]`, () => [
//     {
//       value: mapPromiseWrapper(data.unitPrice, (unitPrice) => {
//         const lineTotal = unitPrice * data.quantity;
//         log(
//           `compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`,
//         );
//         return lineTotal;
//       }),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const lineTotal = ({
  data,
  self,
}: {
  readonly data: {
    readonly unitPrice: PromiseWrapper<number>;
    readonly quantity: number;
  };
  readonly self: typeof OrderLine;
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged(`OrderLine.lineTotal [${self.productId}]`, () => [
    {
      value: mapPromiseWrapper(data.unitPrice, (unitPrice) => {
        const lineTotal = unitPrice * data.quantity;
        log(
          `compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`,
        );
        return lineTotal;
      }),
      map: mapPromiseWrapper,
    },
    () => {},
  ]);
