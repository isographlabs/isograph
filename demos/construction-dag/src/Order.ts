// The Query and Order entities, and every field on them that OrderSummary's selection reaches except Query.OrderSummary
// (OrderSummary.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment directly above
// the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared in these files. The runtime knows nothing about time or about what fields return. A
// field declared without `to` returns its value. A field declared with `to` returns `{ noSelectionSet,
// mergedSelectionSet, readerSelectionSet }`. A field declared `@disposable` returns a pair of that and a cleanup, and a
// field without the directive has no cleanup. `noSelectionSet` returns what a reader that wrote no braces under the
// field gets. `mergedSelectionSet` is called once when some reader wrote braces under the field. It receives
// `constructRecord`, which constructs the fields selected on one record and returns them with their cleanup, calls it
// once on each record the field leads to, and returns the results in the field's own structure with one cleanup for
// them. `readerSelectionSet` is called once for each reader that wrote braces, with what `mergedSelectionSet` returned
// and that reader's `read` function, and returns that reader's result. A field on Order receives the order's JSON as
// `self`. A field that points to a record loads something that leads to that record, and returns the
// `mergedSelectionSet` and `readerSelectionSet` functions for that type. The fields selected under the field are
// constructed on that record once it arrives. Every derived value is computed in its field's constructor, once its
// inputs resolve; reading a value computes nothing. `logged` logs the constructor and destructor call of a field
// declared `@disposable`; `log` logs each other constructor call and each computed value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import type { ConstructedField, PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  fetchDisposable,
  mergedSelectionSetOfNonNullablePromiseWrapper,
  readerSelectionSetOfNonNullablePromiseWrapper,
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

// A `to Order` field loads a PromiseWrapper of the order's JSON. Its `mergedSelectionSet` function, from
// `mergedSelectionSetOfNonNullablePromiseWrapper`, constructs the fields on the record once the wrapper resolves.

// export const order = iso(`
//   field Query.order($id: ID!) to Order @disposable
// `)(
//   ({
//     parameters,
//   }: {
//     readonly parameters: { readonly id: string };
//   }): ItemCleanupPair<ConstructedField<typeof Order>> =>
//     logged('Query.order', function construct() {
//       const [wrapper, cancel] = fetchDisposable<typeof Order>(
//         `/orders/${parameters.id}`,
//       );
//       return [
//         {
//           noSelectionSet: () => mapPromiseWrapper(wrapper, () => true),
//           mergedSelectionSet:
//             mergedSelectionSetOfNonNullablePromiseWrapper(wrapper),
//           readerSelectionSet: readerSelectionSetOfNonNullablePromiseWrapper,
//         },
//         cancel,
//       ];
//     }),
// );
export const order = ({
  parameters,
}: {
  readonly parameters: { readonly id: string };
}): ItemCleanupPair<ConstructedField<typeof Order>> =>
  logged('Query.order', function construct() {
    const [wrapper, cancel] = fetchDisposable<typeof Order>(
      `/orders/${parameters.id}`,
    );
    return [
      {
        noSelectionSet: () => mapPromiseWrapper(wrapper, () => true),
        mergedSelectionSet:
          mergedSelectionSetOfNonNullablePromiseWrapper(wrapper),
        readerSelectionSet: readerSelectionSetOfNonNullablePromiseWrapper,
      },
      cancel,
    ];
  });

// export const customer = iso(`
//   field Order.customer
// `)(({ self }: { readonly self: typeof Order }): string => {
//   log('construct Order.customer');
//   return self.customer;
// });
export const customer = ({ self }: { readonly self: typeof Order }): string => {
  log('construct Order.customer');
  return self.customer;
};

// The price of one US dollar in `currency`. It does not read `self`; its request starts when the field is constructed,
// which is once the order has arrived, since the field sits on the order's record.

// export const exchangeRate = iso(`
//   field Order.exchangeRate($currency: String!) @disposable
// `)(
//   ({
//     parameters,
//   }: {
//     readonly parameters: { readonly currency: string };
//   }): ItemCleanupPair<PromiseWrapper<number>> =>
//     logged('Order.exchangeRate', function construct() {
//       const [wrapper, cancel] = fetchDisposable<number>(
//         `/usd-rates/${parameters.currency}`,
//       );
//       return [wrapper, cancel];
//     }),
// );
export const exchangeRate = ({
  parameters,
}: {
  readonly parameters: { readonly currency: string };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.exchangeRate', function construct() {
    const [wrapper, cancel] = fetchDisposable<number>(
      `/usd-rates/${parameters.currency}`,
    );
    return [wrapper, cancel];
  });

/** A line in Order.subtotal's selection: the selection set `{ lineTotal }` on that line. */
type LineItem = { readonly lineTotal: PromiseWrapper<number> };

/**
 * The `mergedSelectionSet` function of a field that leads to a list of records.
 */
const mergedSelectionSetOfList =
  <R>(list: ReadonlyArray<R>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<ReadonlyArray<C>> =>
    joinCleanups(...list.map(constructRecord));

/**
 * The `readerSelectionSet` function of such a field. A reader gets a list with its object for each record.
 */
const readerSelectionSetOfList = <C, T extends object>(
  constructed: ReadonlyArray<C>,
  read: (constructedRecord: C) => T,
): ReadonlyArray<T> => constructed.map(read);

// A list. executeEntrypoint constructs it once, like any other field, and does not know that its value is a list: the
// list is the business of the field's `mergedSelectionSet` and `readerSelectionSet` functions. The lines are on the
// order's record. For each line, the field starts the product fetch when it is constructed, so the product fetches
// start in parallel. The value is one OrderLine record per line, whose backing data holds that fetch, and
// `mergedSelectionSet` constructs the fields selected under `lines` on each of them, and returns one cleanup for all of
// them. The field's own cleanup cancels every fetch that has not ended.

// export const lines = iso(`
//   field Order.lines to Array<OrderLine> @disposable
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof Order;
//   }): ItemCleanupPair<ConstructedField<typeof OrderLine>> =>
//     logged('Order.lines', function construct() {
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
//       return [
//         {
//           noSelectionSet: () => orderLines.length,
//           mergedSelectionSet: mergedSelectionSetOfList(orderLines),
//           readerSelectionSet: readerSelectionSetOfList,
//         },
//         cancel,
//       ];
//     }),
// );
export const lines = ({
  self,
}: {
  readonly self: typeof Order;
}): ItemCleanupPair<ConstructedField<typeof OrderLine>> =>
  logged('Order.lines', function construct() {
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
    return [
      {
        noSelectionSet: () => orderLines.length,
        mergedSelectionSet: mergedSelectionSetOfList(orderLines),
        readerSelectionSet: readerSelectionSetOfList,
      },
      cancel,
    ];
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
// }): PromiseWrapper<number> => {
//   log('construct Order.subtotal');
//   return mapPromiseWrapper(
//     allPromiseWrappers(data.lines.map((item) => item.lineTotal)),
//     (lineTotals) => {
//       const subtotal = lineTotals.reduce(
//         (sum, lineTotal) => sum + lineTotal,
//         0,
//       );
//       log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
//       return subtotal;
//     },
//   );
// });
export const subtotal = ({
  data,
}: {
  readonly data: { readonly lines: ReadonlyArray<LineItem> };
}): PromiseWrapper<number> => {
  log('construct Order.subtotal');
  return mapPromiseWrapper(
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
};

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
// }): PromiseWrapper<number> => {
//   log('construct Order.tax');
//   return mapPromiseWrapper(data.subtotal, (subtotal) => {
//     const tax = Math.round(subtotal * TAX_RATE);
//     log(`compute Order.tax = ${formatUsd(tax)}`);
//     return tax;
//   });
// });
export const tax = ({
  data,
}: {
  readonly data: { readonly subtotal: PromiseWrapper<number> };
}): PromiseWrapper<number> => {
  log('construct Order.tax');
  return mapPromiseWrapper(data.subtotal, (subtotal) => {
    const tax = Math.round(subtotal * TAX_RATE);
    log(`compute Order.tax = ${formatUsd(tax)}`);
    return tax;
  });
};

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
// }): PromiseWrapper<number> => {
//   log('construct Order.total');
//   return mapPromiseWrapper(
//     allPromiseWrappers([data.subtotal, data.tax]),
//     ([subtotal, tax]) => {
//       const total = subtotal + tax;
//       log(`compute Order.total = ${formatUsd(total)}`);
//       return total;
//     },
//   );
// });
export const total = ({
  data,
}: {
  readonly data: {
    readonly subtotal: PromiseWrapper<number>;
    readonly tax: PromiseWrapper<number>;
  };
}): PromiseWrapper<number> => {
  log('construct Order.total');
  return mapPromiseWrapper(
    allPromiseWrappers([data.subtotal, data.tax]),
    ([subtotal, tax]) => {
      const total = subtotal + tax;
      log(`compute Order.total = ${formatUsd(total)}`);
      return total;
    },
  );
};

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
// }): PromiseWrapper<Money> => {
//   log('construct Order.convertedTotal');
//   return mapPromiseWrapper(
//     allPromiseWrappers([data.total, data.exchangeRate]),
//     ([total, rate]) => {
//       const converted = {
//         cents: Math.round(total * rate),
//         currency: parameters.currency,
//       };
//       log(`compute Order.convertedTotal = ${formatMoney(converted)}`);
//       return converted;
//     },
//   );
// });
export const convertedTotal = ({
  data,
  parameters,
}: {
  readonly data: {
    readonly total: PromiseWrapper<number>;
    readonly exchangeRate: PromiseWrapper<number>;
  };
  readonly parameters: { readonly currency: string };
}): PromiseWrapper<Money> => {
  log('construct Order.convertedTotal');
  return mapPromiseWrapper(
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
};
