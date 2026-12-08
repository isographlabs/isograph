// The OrderLine entity and its fields: the iso literals the user writes, converted by hand. Each literal sits in a
// comment directly above the code it turns into. These are the fields of the item plan that Order.lines runs once per
// line of the order. `logged` logs each constructor and destructor call; `log` logs each computed value.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatUsd } from './money.ts';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers.ts';

type ProductJson = { readonly unitPriceCents: number };

/** What the order says about the line, and the /products/:id fetch. */
type OrderLineData = {
  readonly productId: string;
  readonly quantity: number;
  readonly product: PromiseWrapper<ProductJson>;
};

// iso(`entity OrderLine`)<OrderLineData>();
export type OrderLine = OrderLineData;

// The item plan's root node, on no record. Order.lines binds `productId` and `quantity` to the line's values. The
// product fetch starts when the field is constructed; productId and quantity are known before it ends.

// export const orderLine = iso(`
//   field Query.orderLine($productId: ID!, $quantity: Int!) to OrderLine
// `)(({ parameters }): ItemCleanupPair<OrderLine> =>
//   logged(`Query.orderLine(productId: ${parameters.productId})`, () => {
//     const [product, cleanup] = fetchDisposable<ProductJson>(`/products/${parameters.productId}`);
//     return [{ productId: parameters.productId, quantity: parameters.quantity, product }, cleanup];
//   }),
// );
export const orderLine = ({
  parameters,
}: {
  readonly parameters: {
    readonly productId: string;
    readonly quantity: number;
  };
}): ItemCleanupPair<OrderLine> =>
  logged(`Query.orderLine(productId: ${parameters.productId})`, () => {
    const [product, cleanup] = fetchDisposable<ProductJson>(
      `/products/${parameters.productId}`,
    );
    return [
      {
        productId: parameters.productId,
        quantity: parameters.quantity,
        product,
      },
      cleanup,
    ];
  });

// A scalar that is known at construction: its value is a number, not a PromiseWrapper.

// export const quantity = iso(`
//   field OrderLine.quantity
// `)(({ self }): ItemCleanupPair<number> =>
//   logged(`OrderLine.quantity [${self.productId}]`, () => [self.quantity, () => {}]),
// );
export const quantity = ({
  self,
}: {
  readonly self: OrderLine;
}): ItemCleanupPair<number> =>
  logged(`OrderLine.quantity [${self.productId}]`, () => [
    self.quantity,
    () => {},
  ]);

// export const unitPrice = iso(`
//   field OrderLine.unitPrice
// `)(({ self }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged(`OrderLine.unitPrice [${self.productId}]`, () => [mapPromiseWrapper(self.product, (p) => p.unitPriceCents), () => {}]),
// );
export const unitPrice = ({
  self,
}: {
  readonly self: OrderLine;
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged(`OrderLine.unitPrice [${self.productId}]`, () => [
    mapPromiseWrapper(self.product, (product) => product.unitPriceCents),
    () => {},
  ]);

// The product of the two is computed once, when the price arrives, not when the value is read.

// export const lineTotal = iso(`
//   field OrderLine.lineTotal {
//     unitPrice
//     quantity
//   }
// `)(({ data, self }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged(`OrderLine.lineTotal [${self.productId}]`, () => [
//     mapPromiseWrapper(data.unitPrice, (unitPrice) => {
//       const lineTotal = unitPrice * data.quantity;
//       log(`compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`);
//       return lineTotal;
//     }),
//     () => {},
//   ]),
// );
export const lineTotal = ({
  data,
  self,
}: {
  readonly data: {
    readonly unitPrice: PromiseWrapper<number>;
    readonly quantity: number;
  };
  readonly self: OrderLine;
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged(`OrderLine.lineTotal [${self.productId}]`, () => [
    mapPromiseWrapper(data.unitPrice, (unitPrice) => {
      const lineTotal = unitPrice * data.quantity;
      log(
        `compute OrderLine.lineTotal [${self.productId}] = ${formatUsd(lineTotal)}`,
      );
      return lineTotal;
    }),
    () => {},
  ]);
