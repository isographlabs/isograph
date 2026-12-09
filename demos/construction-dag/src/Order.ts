// The Query and Order entities, and every field on them that OrderSummary's selection reaches except Query.OrderSummary
// (OrderSummary.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment directly above
// the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared in these files. The runtime knows nothing about time or about what fields return. A
// field returns `[{ value, map }, cleanup]`. A field on Order receives the order's JSON as `self`. A field that points
// to a record returns a value that leads to that record, and the map for that value's type; the runtime calls the map
// to construct the fields selected under the field on the record, once the map hands it over. Every derived value is
// computed in its field's constructor, once its inputs resolve; reading a value computes nothing. `logged` logs each
// constructor and destructor call; `log` logs each computed value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  applyDirectly,
  fetchDisposable,
  type Mappable,
  mapPromiseWrapper,
} from './promiseHelpers.ts';
import type { OrderLine, ProductJson } from './OrderLine.ts';

// An entity's backing data is the `self` its fields receive. The user exports the entity's literal as a const; the
// Babel plugin does not add the export. Fields and generated files import that const as a type and write
// `typeof Order` for the backing type. There is no second export of a type. The Query record is backed by null, and an
// Order record by the order's JSON. Converted by hand, each literal is a declaration with no run-time value, because
// nothing reads the value.
// export const Query = iso(`entity Query`)<null>();
export declare const Query: null;

// export const Order = iso(`entity Order`)<{ readonly customer: string; readonly lines: ReadonlyArray<{ readonly productId: string; readonly quantity: number }> }>();
export declare const Order: {
  readonly customer: string;
  readonly lines: ReadonlyArray<{
    readonly productId: string;
    readonly quantity: number;
  }>;
};

// A `to Order` field's value is a PromiseWrapper of the order's JSON. Its map, `mapPromiseWrapper`, hands the record
// over once the wrapper resolves.

// export const order = iso(`
//   field Query.order($id: ID!) to Order
// `)(({
//   parameters,
// }: {
//   readonly parameters: { readonly id: string };
// }): ItemCleanupPair<Mappable<PromiseWrapper<typeof Order>, typeof Order>> =>
//   logged('Query.order', () => {
//     const [wrapper, cancel] = fetchDisposable<typeof Order>(
//       `/orders/${parameters.id}`,
//     );
//     return [{ value: wrapper, map: mapPromiseWrapper }, cancel];
//   }));
export const order = ({
  parameters,
}: {
  readonly parameters: { readonly id: string };
}): ItemCleanupPair<Mappable<PromiseWrapper<typeof Order>, typeof Order>> =>
  logged('Query.order', () => {
    const [wrapper, cancel] = fetchDisposable<typeof Order>(
      `/orders/${parameters.id}`,
    );
    return [{ value: wrapper, map: mapPromiseWrapper }, cancel];
  });

// export const customer = iso(`
//   field Order.customer
// `)(({
//   self,
// }: {
//   readonly self: typeof Order;
// }): ItemCleanupPair<Mappable<string, string>> =>
//   logged('Order.customer', () => [
//     { value: self.customer, map: applyDirectly },
//     () => {},
//   ]));
export const customer = ({
  self,
}: {
  readonly self: typeof Order;
}): ItemCleanupPair<Mappable<string, string>> =>
  logged('Order.customer', () => [
    { value: self.customer, map: applyDirectly },
    () => {},
  ]);

// The price of one US dollar in `currency`. It does not read `self`; its request starts when the field is constructed,
// which is once the order has arrived, since the field sits on the order's record.

// export const exchangeRate = iso(`
//   field Order.exchangeRate($currency: String!)
// `)(({
//   parameters,
// }: {
//   readonly parameters: { readonly currency: string };
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged('Order.exchangeRate', () => {
//     const [wrapper, cancel] = fetchDisposable<number>(
//       `/usd-rates/${parameters.currency}`,
//     );
//     return [{ value: wrapper, map: mapPromiseWrapper }, cancel];
//   }));
export const exchangeRate = ({
  parameters,
}: {
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged('Order.exchangeRate', () => {
    const [wrapper, cancel] = fetchDisposable<number>(
      `/usd-rates/${parameters.currency}`,
    );
    return [{ value: wrapper, map: mapPromiseWrapper }, cancel];
  });

/** A line in Order.subtotal's selection: the selection set `{ lineTotal }` on that line. */
export type LineItem = { readonly lineTotal: PromiseWrapper<number> };

/** The map of a list of records: the function runs once on each element. */
export const mapList = <R, T>(
  list: ReadonlyArray<R>,
  getSelectionSet: (record: R) => T,
): ReadonlyArray<T> => list.map((record) => getSelectionSet(record));

// A list. loadEntrypoint constructs it once, like any other field, and does not know that its value is a list: the
// list is the map's business. The lines are on the order's record. For each line, the field starts the product fetch
// when it is constructed, so the product fetches start in parallel. The value is one OrderLine record per line, whose
// backing data holds that fetch, and the map runs the selection set written under `lines` on each of them. The cleanup
// cancels every fetch that has not ended; the runtime disposes the fields it constructed on each line's record.

// export const lines = iso(`
//   field Order.lines to Array<OrderLine>
// `)(({
//   self,
// }: {
//   readonly self: typeof Order;
// }): ItemCleanupPair<
//   Mappable<ReadonlyArray<typeof OrderLine>, typeof OrderLine>
// > =>
//   logged('Order.lines', () => {
//     const [orderLines, cancel] = joinCleanups(
//       ...self.lines.map(
//         ({ productId, quantity }): ItemCleanupPair<typeof OrderLine> => {
//           const [product, cancelProduct] = fetchDisposable<ProductJson>(
//             `/products/${productId}`,
//           );
//           return [{ productId, quantity, product }, cancelProduct];
//         },
//       ),
//     );
//     return [{ value: orderLines, map: mapList }, cancel];
//   }));
export const lines = ({
  self,
}: {
  readonly self: typeof Order;
}): ItemCleanupPair<
  Mappable<ReadonlyArray<typeof OrderLine>, typeof OrderLine>
> =>
  logged('Order.lines', () => {
    const [orderLines, cancel] = joinCleanups(
      ...self.lines.map(
        ({ productId, quantity }): ItemCleanupPair<typeof OrderLine> => {
          const [product, cancelProduct] = fetchDisposable<ProductJson>(
            `/products/${productId}`,
          );
          return [{ productId, quantity, product }, cancelProduct];
        },
      ),
    );
    return [{ value: orderLines, map: mapList }, cancel];
  });

// Waits for every line's total.

// export const subtotal = iso(`
//   field Order.subtotal {
//     lines {
//       lineTotal
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly lines: ReadonlyArray<LineItem> };
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged('Order.subtotal', () => [
//     {
//       value: mapPromiseWrapper(
//         allPromiseWrappers(data.lines.map((item) => item.lineTotal)),
//         (lineTotals) => {
//           const subtotal = lineTotals.reduce(
//             (sum, lineTotal) => sum + lineTotal,
//             0,
//           );
//           log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
//           return subtotal;
//         },
//       ),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const subtotal = ({
  data,
}: {
  readonly data: { readonly lines: ReadonlyArray<LineItem> };
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged('Order.subtotal', () => [
    {
      value: mapPromiseWrapper(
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
      map: mapPromiseWrapper,
    },
    () => {},
  ]);

const TAX_RATE = 0.08;

// tax and total both select subtotal, and total also selects tax: subtotal is one node, constructed once, and its
// value is computed once.

// export const tax = iso(`
//   field Order.tax {
//     subtotal
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly subtotal: PromiseWrapper<number> };
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged('Order.tax', () => [
//     {
//       value: mapPromiseWrapper(data.subtotal, (subtotal) => {
//         const tax = Math.round(subtotal * TAX_RATE);
//         log(`compute Order.tax = ${formatUsd(tax)}`);
//         return tax;
//       }),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const tax = ({
  data,
}: {
  readonly data: { readonly subtotal: PromiseWrapper<number> };
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged('Order.tax', () => [
    {
      value: mapPromiseWrapper(data.subtotal, (subtotal) => {
        const tax = Math.round(subtotal * TAX_RATE);
        log(`compute Order.tax = ${formatUsd(tax)}`);
        return tax;
      }),
      map: mapPromiseWrapper,
    },
    () => {},
  ]);

// export const total = iso(`
//   field Order.total {
//     subtotal
//     tax
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly subtotal: PromiseWrapper<number>;
//     readonly tax: PromiseWrapper<number>;
//   };
// }): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
//   logged('Order.total', () => [
//     {
//       value: mapPromiseWrapper(
//         allPromiseWrappers([data.subtotal, data.tax]),
//         ([subtotal, tax]) => {
//           const total = subtotal + tax;
//           log(`compute Order.total = ${formatUsd(total)}`);
//           return total;
//         },
//       ),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const total = ({
  data,
}: {
  readonly data: {
    readonly subtotal: PromiseWrapper<number>;
    readonly tax: PromiseWrapper<number>;
  };
}): ItemCleanupPair<Mappable<PromiseWrapper<number>, number>> =>
  logged('Order.total', () => [
    {
      value: mapPromiseWrapper(
        allPromiseWrappers([data.subtotal, data.tax]),
        ([subtotal, tax]) => {
          const total = subtotal + tax;
          log(`compute Order.total = ${formatUsd(total)}`);
          return total;
        },
      ),
      map: mapPromiseWrapper,
    },
    () => {},
  ]);

// The order's total, which waits for the product fetches, and the exchange rate, which does not wait for anything.
// `$currency` is this field's parameter; the selection passes it on to exchangeRate.

// export const convertedTotal = iso(`
//   field Order.convertedTotal($currency: String!) {
//     total
//     exchangeRate(currency: $currency)
//   }
// `)(({
//   data,
//   parameters,
// }: {
//   readonly data: {
//     readonly total: PromiseWrapper<number>;
//     readonly exchangeRate: PromiseWrapper<number>;
//   };
//   readonly parameters: { readonly currency: string };
// }): ItemCleanupPair<Mappable<PromiseWrapper<Money>, Money>> =>
//   logged('Order.convertedTotal', () => [
//     {
//       value: mapPromiseWrapper(
//         allPromiseWrappers([data.total, data.exchangeRate]),
//         ([total, rate]) => {
//           const converted = {
//             cents: Math.round(total * rate),
//             currency: parameters.currency,
//           };
//           log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
//           return converted;
//         },
//       ),
//       map: mapPromiseWrapper,
//     },
//     () => {},
//   ]));
export const convertedTotal = ({
  data,
  parameters,
}: {
  readonly data: {
    readonly total: PromiseWrapper<number>;
    readonly exchangeRate: PromiseWrapper<number>;
  };
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<Mappable<PromiseWrapper<Money>, Money>> =>
  logged('Order.convertedTotal', () => [
    {
      value: mapPromiseWrapper(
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
      map: mapPromiseWrapper,
    },
    () => {},
  ]);
