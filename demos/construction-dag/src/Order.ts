// The Query and Order entities, and every field on them that OrderSummary's selection reaches except Query.OrderSummary
// (OrderSummary.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment directly above
// the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared in these files. The runtime knows nothing about time or about what fields return. A
// field on Order receives the order's JSON as `self`; a field that points to a record decides when that record exists,
// and only then loads the selection set written under it, through `getSelectionSet`. Every derived value is computed in its field's
// constructor, once its inputs resolve; reading a value computes nothing. `logged` logs each constructor and destructor
// call; `log` logs each computed value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { type PromiseWrapper, wrapResolvedValue } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  chainDisposable,
  fetchDisposable,
  mapPromiseWrapper,
} from './promiseHelpers.ts';
import type { OrderLine, ProductJson } from './OrderLine.ts';

type OrderJson = {
  readonly customer: string;
  readonly lines: ReadonlyArray<{
    readonly productId: string;
    readonly quantity: number;
  }>;
};

// Entities, with the type of the data that backs each record. `entity` declarations are not supported, so each entity
// is a type alias for its backing data. Query is the root entity; its record's backing data is null.

// iso(`entity Query`)<null>();

// iso(`entity Order`)<OrderJson>();
export type Order = OrderJson;

// A `to Order` field's value holds the selection set written under it, once the order's record exists.

// export const order = iso(`
//   field Query.order($id: ID!) to Order
// `)(({ parameters, getSelectionSet }) =>
//   logged('Query.order', () => {
//     const [response, cancel] = fetchDisposable(`/orders/${parameters.id}`);
//     const [value, dispose] = chainDisposable(response, (json) => {
//       const [selectionSet, cleanup] = getSelectionSet(json);
//       return [wrapResolvedValue(selectionSet), cleanup];
//     });
//     return [value, () => { dispose(); cancel(); }];
//   }),
// );
export const order = <T extends object>({
  parameters,
  getSelectionSet,
}: {
  readonly parameters: { readonly id: string };
  readonly getSelectionSet: (record: Order) => ItemCleanupPair<T>;
}): ItemCleanupPair<PromiseWrapper<T>> =>
  logged('Query.order', () => {
    const [response, cancel] = fetchDisposable<Order>(
      `/orders/${parameters.id}`,
    );
    const [value, dispose] = chainDisposable<Order, T>(response, (json) => {
      const [selectionSet, cleanup] = getSelectionSet(json);
      return [wrapResolvedValue(selectionSet), cleanup];
    });
    return [
      value,
      () => {
        dispose();
        cancel();
      },
    ];
  });

// export const customer = iso(`
//   field Order.customer
// `)(({ self }) => logged('Order.customer', () => [self.customer, () => {}]));
export const customer = ({
  self,
}: {
  readonly self: Order;
}): ItemCleanupPair<string> =>
  logged('Order.customer', () => [self.customer, () => {}]);

// The price of one US dollar in `currency`. It does not read `self`; its request starts when the field is constructed,
// which is once the order has arrived, since the field sits on the order's record.

// export const exchangeRate = iso(`
//   field Order.exchangeRate($currency: String!)
// `)(({ parameters }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged('Order.exchangeRate', () => fetchDisposable(`/usd-rates/${parameters.currency}`)),
// );
export const exchangeRate = ({
  parameters,
}: {
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.exchangeRate', () =>
    fetchDisposable(`/usd-rates/${parameters.currency}`),
  );

/** A line in Order.subtotal's selection: the selection set `{ lineTotal }` on that line. */
export type LineItem = { readonly lineTotal: PromiseWrapper<number> };

// A list, handled entirely inside this field: loadEntrypoint constructs it once, like any other field, and does not
// know that its value is a list. The lines are on the order's record. For each line, the field starts the product
// fetch and loads the selection set written under `lines` on the line's record, whose backing data holds that fetch;
// the product fetches start in parallel. The cleanup disposes every loaded selection set and cancels every fetch.

// export const lines = iso(`
//   field Order.lines to Array<OrderLine>
// `)(({ self, getSelectionSet }) =>
//   logged('Order.lines', () =>
//     joinCleanups(
//       ...self.lines.map(({ productId, quantity }) => {
//         const [product, cancel] = fetchDisposable(`/products/${productId}`);
//         const [item, cleanup] = getSelectionSet({ productId, quantity, product });
//         return [item, () => { cleanup(); cancel(); }];
//       }),
//     ),
//   ),
// );
export const lines = <T extends object>({
  self,
  getSelectionSet,
}: {
  readonly self: Order;
  readonly getSelectionSet: (record: OrderLine) => ItemCleanupPair<T>;
}): ItemCleanupPair<ReadonlyArray<T>> =>
  logged('Order.lines', () =>
    joinCleanups(
      ...self.lines.map(({ productId, quantity }): ItemCleanupPair<T> => {
        const [product, cancel] = fetchDisposable<ProductJson>(
          `/products/${productId}`,
        );
        const [item, cleanup] = getSelectionSet({
          productId,
          quantity,
          product,
        });
        return [
          item,
          () => {
            cleanup();
            cancel();
          },
        ];
      }),
    ),
  );

// Waits for every line's total.

// export const subtotal = iso(`
//   field Order.subtotal {
//     lines { lineTotal }
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged('Order.subtotal', () => [
//     mapPromiseWrapper(allPromiseWrappers(data.lines.map((item) => item.lineTotal)), (lineTotals) => {
//       const subtotal = lineTotals.reduce((sum, lineTotal) => sum + lineTotal, 0);
//       log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
//       return subtotal;
//     }),
//     () => {},
//   ]),
// );
export const subtotal = ({
  data,
}: {
  readonly data: { readonly lines: ReadonlyArray<LineItem> };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.subtotal', () => [
    mapPromiseWrapper(
      allPromiseWrappers(data.lines.map((item) => item.lineTotal)),
      (lineTotals) => {
        const subtotal = lineTotals.reduce(
          (sum, lineTotal) => sum + lineTotal,
          0,
        );
        log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
        return subtotal;
      },
    ),
    () => {},
  ]);

const TAX_RATE = 0.08;

// tax and total both select subtotal, and total also selects tax: subtotal is one node, constructed once, and its
// value is computed once.

// export const tax = iso(`
//   field Order.tax {
//     subtotal
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged('Order.tax', () => [
//     mapPromiseWrapper(data.subtotal, (subtotal) => {
//       const tax = Math.round(subtotal * TAX_RATE);
//       log(`compute Order.tax = ${formatUsd(tax)}`);
//       return tax;
//     }),
//     () => {},
//   ]),
// );
export const tax = ({
  data,
}: {
  readonly data: { readonly subtotal: PromiseWrapper<number> };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.tax', () => [
    mapPromiseWrapper(data.subtotal, (subtotal) => {
      const tax = Math.round(subtotal * TAX_RATE);
      log(`compute Order.tax = ${formatUsd(tax)}`);
      return tax;
    }),
    () => {},
  ]);

// export const total = iso(`
//   field Order.total {
//     subtotal
//     tax
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged('Order.total', () => [
//     mapPromiseWrapper(allPromiseWrappers([data.subtotal, data.tax]), ([subtotal, tax]) => {
//       const total = subtotal + tax;
//       log(`compute Order.total = ${formatUsd(total)}`);
//       return total;
//     }),
//     () => {},
//   ]),
// );
export const total = ({
  data,
}: {
  readonly data: {
    readonly subtotal: PromiseWrapper<number>;
    readonly tax: PromiseWrapper<number>;
  };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.total', () => [
    mapPromiseWrapper(
      allPromiseWrappers([data.subtotal, data.tax]),
      ([subtotal, tax]) => {
        const total = subtotal + tax;
        log(`compute Order.total = ${formatUsd(total)}`);
        return total;
      },
    ),
    () => {},
  ]);

// The order's total, which waits for the product fetches, and the exchange rate, which does not wait for anything.
// `$currency` is this field's parameter; the selection passes it on to exchangeRate.

// export const convertedTotal = iso(`
//   field Order.convertedTotal($currency: String!) {
//     total
//     exchangeRate(currency: $currency)
//   }
// `)(({ data, parameters }): ItemCleanupPair<PromiseWrapper<Money>> =>
//   logged('Order.convertedTotal', () => [
//     mapPromiseWrapper(allPromiseWrappers([data.total, data.exchangeRate]), ([total, rate]) => {
//       const converted = { cents: Math.round(total * rate), currency: parameters.currency };
//       log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
//       return converted;
//     }),
//     () => {},
//   ]),
// );
export const convertedTotal = ({
  data,
  parameters,
}: {
  readonly data: {
    readonly total: PromiseWrapper<number>;
    readonly exchangeRate: PromiseWrapper<number>;
  };
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<PromiseWrapper<Money>> =>
  logged('Order.convertedTotal', () => [
    mapPromiseWrapper(
      allPromiseWrappers([data.total, data.exchangeRate]),
      ([total, rate]) => {
        const converted = {
          cents: Math.round(total * rate),
          currency: parameters.currency,
        };
        log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
        return converted;
      },
    ),
    () => {},
  ]);
