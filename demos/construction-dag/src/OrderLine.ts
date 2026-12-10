// The OrderLine entity and its fields: the iso literals the user writes, converted by hand. Each literal sits in a
// comment directly above the code it turns into. Order.lines' map runs the selection set written under it once per line
// of the order, on that line's record. `logged` logs each constructor and destructor call; `log` logs each computed value.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { FieldMap, PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatUsd } from './money.ts';
import {
  applyDirectly,
  mapNonNullablePromiseWrapper,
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
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof OrderLine;
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged(`OrderLine.quantity [${self.productId}]`, () => [
//       applyDirectly(self.quantity, self.quantity),
//       () => {},
//     ]),
// );
export const quantity = ({
  self,
}: {
  readonly self: typeof OrderLine;
}): ItemCleanupPair<FieldMap<number>> =>
  logged(`OrderLine.quantity [${self.productId}]`, () => [
    applyDirectly(self.quantity, self.quantity),
    () => {},
  ]);

// export const unitPrice = iso(`
//   field OrderLine.unitPrice
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof OrderLine;
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged(`OrderLine.unitPrice [${self.productId}]`, () => {
//       const value = mapPromiseWrapper(
//         self.product,
//         (product) => product.unitPriceCents,
//       );
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
// );
export const unitPrice = ({
  self,
}: {
  readonly self: typeof OrderLine;
}): ItemCleanupPair<FieldMap<number>> =>
  logged(`OrderLine.unitPrice [${self.productId}]`, () => {
    const value = mapPromiseWrapper(
      self.product,
      (product) => product.unitPriceCents,
    );
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });

// The product of the two is computed once, when the price arrives, not when the value is read.

// export const lineTotal = iso(`
//   field OrderLine.lineTotal {
//     unitPrice
//     quantity
//   }
// `)(
//   ({
//     data,
//     self,
//   }: {
//     readonly data: {
//       readonly unitPrice: PromiseWrapper<number>;
//       readonly quantity: number;
//     };
//     readonly self: typeof OrderLine;
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged(`OrderLine.lineTotal [${self.productId}]`, () => {
//       const value = mapPromiseWrapper(data.unitPrice, (unitPrice) => {
//         const lineTotal = unitPrice * data.quantity;
//         log(
//           `compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`,
//         );
//         return lineTotal;
//       });
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
// );
export const lineTotal = ({
  data,
  self,
}: {
  readonly data: {
    readonly unitPrice: PromiseWrapper<number>;
    readonly quantity: number;
  };
  readonly self: typeof OrderLine;
}): ItemCleanupPair<FieldMap<number>> =>
  logged(`OrderLine.lineTotal [${self.productId}]`, () => {
    const value = mapPromiseWrapper(data.unitPrice, (unitPrice) => {
      const lineTotal = unitPrice * data.quantity;
      log(
        `compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`,
      );
      return lineTotal;
    });
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });
