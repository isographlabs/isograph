// The Query and Order entities, and every field on them that OrderSummary's selection reaches except Query.OrderSummary
// (OrderSummary.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment directly above
// the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared in these files. The runtime knows nothing about time or about what fields return. A
// field returns `[map, cleanup]`. `map` receives the field's readers and returns one result per reader. A field on
// Order receives the order's JSON as `self`. A field that points to a record loads something that leads to that record,
// and returns the map for that type. The map hands each reader the record once it arrives, and the runtime constructs
// the fields selected under the field on that record the first time a reader reads it. Every derived value is computed
// in its field's constructor, once its inputs resolve; reading a value computes nothing. `logged` logs each constructor
// and destructor call; `log` logs each computed value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import type { FieldMap, PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  applyDirectly,
  fetchDisposable,
  mapNonNullablePromiseWrapper,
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

// A `to Order` field loads a PromiseWrapper of the order's JSON. Its map, `mapNonNullablePromiseWrapper`, hands the
// record to each reader once the wrapper resolves.

// export const order = iso(`
//   field Query.order($id: ID!) to Order
// `)(
//   ({
//     parameters,
//   }: {
//     readonly parameters: { readonly id: string };
//   }): ItemCleanupPair<FieldMap<typeof Order>> =>
//     logged('Query.order', () => {
//       const [wrapper, cancel] = fetchDisposable<typeof Order>(
//         `/orders/${parameters.id}`,
//       );
//       return [
//         mapNonNullablePromiseWrapper(
//           mapPromiseWrapper(wrapper, () => true),
//           wrapper,
//         ),
//         cancel,
//       ];
//     }),
// );
export const order = ({
  parameters,
}: {
  readonly parameters: { readonly id: string };
}): ItemCleanupPair<FieldMap<typeof Order>> =>
  logged('Query.order', () => {
    const [wrapper, cancel] = fetchDisposable<typeof Order>(
      `/orders/${parameters.id}`,
    );
    return [
      mapNonNullablePromiseWrapper(
        mapPromiseWrapper(wrapper, () => true),
        wrapper,
      ),
      cancel,
    ];
  });

// export const customer = iso(`
//   field Order.customer
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof Order;
//   }): ItemCleanupPair<FieldMap<string>> =>
//     logged('Order.customer', () => [
//       applyDirectly(self.customer, self.customer),
//       () => {},
//     ]),
// );
export const customer = ({
  self,
}: {
  readonly self: typeof Order;
}): ItemCleanupPair<FieldMap<string>> =>
  logged('Order.customer', () => [
    applyDirectly(self.customer, self.customer),
    () => {},
  ]);

// The price of one US dollar in `currency`. It does not read `self`; its request starts when the field is constructed,
// which is once the order has arrived, since the field sits on the order's record.

// export const exchangeRate = iso(`
//   field Order.exchangeRate($currency: String!)
// `)(
//   ({
//     parameters,
//   }: {
//     readonly parameters: { readonly currency: string };
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged('Order.exchangeRate', () => {
//       const [wrapper, cancel] = fetchDisposable<number>(
//         `/usd-rates/${parameters.currency}`,
//       );
//       return [mapNonNullablePromiseWrapper(wrapper, wrapper), cancel];
//     }),
// );
export const exchangeRate = ({
  parameters,
}: {
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<FieldMap<number>> =>
  logged('Order.exchangeRate', () => {
    const [wrapper, cancel] = fetchDisposable<number>(
      `/usd-rates/${parameters.currency}`,
    );
    return [mapNonNullablePromiseWrapper(wrapper, wrapper), cancel];
  });

/** A line in Order.subtotal's selection: the selection set `{ lineTotal }` on that line. */
type LineItem = { readonly lineTotal: PromiseWrapper<number> };

/**
 * The map of a field that leads to a list of records. A reader without braces gets `value`. A reader with a selection
 * set gets a list with its object for each element.
 */
const mapList =
  <R>(value: unknown, list: ReadonlyArray<R>): FieldMap<R> =>
  (readers) =>
    readers.map((reader) => {
      switch (reader.kind) {
        case 'NoSelectionSet':
          return value;
        case 'SelectionSet':
          return list.map((record) => reader.read(record));
      }
    });

// A list. loadEntrypoint constructs it once, like any other field, and does not know that its value is a list: the
// list is the map's business. The lines are on the order's record. For each line, the field starts the product fetch
// when it is constructed, so the product fetches start in parallel. The value is one OrderLine record per line, whose
// backing data holds that fetch, and the map runs the selection set written under `lines` on each of them. The cleanup
// cancels every fetch that has not ended; the runtime disposes the fields it constructed on each line's record.

// export const lines = iso(`
//   field Order.lines to Array<OrderLine>
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof Order;
//   }): ItemCleanupPair<FieldMap<typeof OrderLine>> =>
//     logged('Order.lines', () => {
//       const [orderLines, cancel] = joinCleanups(
//         ...self.lines.map(
//           ({ productId, quantity }): ItemCleanupPair<typeof OrderLine> => {
//             const [product, cancelProduct] = fetchDisposable<ProductJson>(
//               `/products/${productId}`,
//             );
//             return [{ productId, quantity, product }, cancelProduct];
//           },
//         ),
//       );
//       return [mapList(orderLines.length, orderLines), cancel];
//     }),
// );
export const lines = ({
  self,
}: {
  readonly self: typeof Order;
}): ItemCleanupPair<FieldMap<typeof OrderLine>> =>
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
    return [mapList(orderLines.length, orderLines), cancel];
  });

// Waits for every line's total.

// export const subtotal = iso(`
//   field Order.subtotal {
//     lines {
//       lineTotal
//     }
//   }
// `)(
//   ({
//     data,
//   }: {
//     readonly data: { readonly lines: ReadonlyArray<LineItem> };
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged('Order.subtotal', () => {
//       const value = mapPromiseWrapper(
//         allPromiseWrappers(data.lines.map((item) => item.lineTotal)),
//         (lineTotals) => {
//           const subtotal = lineTotals.reduce(
//             (sum, lineTotal) => sum + lineTotal,
//             0,
//           );
//           log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
//           return subtotal;
//         },
//       );
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
// );
export const subtotal = ({
  data,
}: {
  readonly data: { readonly lines: ReadonlyArray<LineItem> };
}): ItemCleanupPair<FieldMap<number>> =>
  logged('Order.subtotal', () => {
    const value = mapPromiseWrapper(
      allPromiseWrappers(data.lines.map((item) => item.lineTotal)),
      (lineTotals) => {
        const subtotal = lineTotals.reduce(
          (sum, lineTotal) => sum + lineTotal,
          0,
        );
        log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
        return subtotal;
      },
    );
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });

const TAX_RATE = 0.08;

// tax and total both select subtotal, and total also selects tax: subtotal is one node, constructed once, and its
// value is computed once.

// export const tax = iso(`
//   field Order.tax {
//     subtotal
//   }
// `)(
//   ({
//     data,
//   }: {
//     readonly data: { readonly subtotal: PromiseWrapper<number> };
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged('Order.tax', () => {
//       const value = mapPromiseWrapper(data.subtotal, (subtotal) => {
//         const tax = Math.round(subtotal * TAX_RATE);
//         log(`compute Order.tax = ${formatUsd(tax)}`);
//         return tax;
//       });
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
// );
export const tax = ({
  data,
}: {
  readonly data: { readonly subtotal: PromiseWrapper<number> };
}): ItemCleanupPair<FieldMap<number>> =>
  logged('Order.tax', () => {
    const value = mapPromiseWrapper(data.subtotal, (subtotal) => {
      const tax = Math.round(subtotal * TAX_RATE);
      log(`compute Order.tax = ${formatUsd(tax)}`);
      return tax;
    });
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });

// export const total = iso(`
//   field Order.total {
//     subtotal
//     tax
//   }
// `)(
//   ({
//     data,
//   }: {
//     readonly data: {
//       readonly subtotal: PromiseWrapper<number>;
//       readonly tax: PromiseWrapper<number>;
//     };
//   }): ItemCleanupPair<FieldMap<number>> =>
//     logged('Order.total', () => {
//       const value = mapPromiseWrapper(
//         allPromiseWrappers([data.subtotal, data.tax]),
//         ([subtotal, tax]) => {
//           const total = subtotal + tax;
//           log(`compute Order.total = ${formatUsd(total)}`);
//           return total;
//         },
//       );
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
// );
export const total = ({
  data,
}: {
  readonly data: {
    readonly subtotal: PromiseWrapper<number>;
    readonly tax: PromiseWrapper<number>;
  };
}): ItemCleanupPair<FieldMap<number>> =>
  logged('Order.total', () => {
    const value = mapPromiseWrapper(
      allPromiseWrappers([data.subtotal, data.tax]),
      ([subtotal, tax]) => {
        const total = subtotal + tax;
        log(`compute Order.total = ${formatUsd(total)}`);
        return total;
      },
    );
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });

// The order's total, which waits for the product fetches, and the exchange rate, which does not wait for anything.
// `$currency` is this field's parameter; the selection passes it on to exchangeRate.

// export const convertedTotal = iso(`
//   field Order.convertedTotal($currency: String!) {
//     total
//     exchangeRate(currency: $currency)
//   }
// `)(
//   ({
//     data,
//     parameters,
//   }: {
//     readonly data: {
//       readonly total: PromiseWrapper<number>;
//       readonly exchangeRate: PromiseWrapper<number>;
//     };
//     readonly parameters: { readonly currency: string };
//   }): ItemCleanupPair<FieldMap<Money>> =>
//     logged('Order.convertedTotal', () => {
//       const value = mapPromiseWrapper(
//         allPromiseWrappers([data.total, data.exchangeRate]),
//         ([total, rate]) => {
//           const converted = {
//             cents: Math.round(total * rate),
//             currency: parameters.currency,
//           };
//           log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
//           return converted;
//         },
//       );
//       return [mapNonNullablePromiseWrapper(value, value), () => {}];
//     }),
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
}): ItemCleanupPair<FieldMap<Money>> =>
  logged('Order.convertedTotal', () => {
    const value = mapPromiseWrapper(
      allPromiseWrappers([data.total, data.exchangeRate]),
      ([total, rate]) => {
        const converted = {
          cents: Math.round(total * rate),
          currency: parameters.currency,
        };
        log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
        return converted;
      },
    );
    return [mapNonNullablePromiseWrapper(value, value), () => {}];
  });
