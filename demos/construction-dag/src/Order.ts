// The Query and Order entities, and every field on them that OrderSummary's selection reaches except Query.OrderSummary
// (OrderSummary.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment directly above
// the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared in these files. The runtime knows nothing about time: an Order record's backing data is
// a PromiseWrapper, and each field decides what to do with that. Every derived value is computed in its field's
// constructor, once its inputs resolve; reading a value computes nothing. `logged` logs each constructor and destructor
// call; `log` logs each computed value.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  loadEntrypoint,
  type PromiseWrapper,
  wrapResolvedValue,
  type VariableName,
} from '@isograph/runtime';
import linePlan from './__isograph/Order/lines/load_plan.ts';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  chainDisposable,
  fetchDisposable,
  mapPromiseWrapper,
} from './promiseHelpers.ts';

type OrderJson = {
  readonly customer: string;
  readonly lines: ReadonlyArray<{
    readonly productId: string;
    readonly quantity: number;
  }>;
};

// Entities, with the type of the data that backs each record. `entity` declarations are not supported, so each entity
// is a type alias for its backing data. Query is the root entity; its one record is the load plan's root node, whose
// value is null.

// iso(`entity Query`)<null>();
export type Query = null;

// iso(`entity Order`)<PromiseWrapper<OrderJson>>();
export type Order = PromiseWrapper<OrderJson>;

// A `to Order` field's value is the data backing an Order record. Nested selections sit on that record.

// export const order = iso(`
//   field Query.order($id: ID!) to Order
// `)(({ parameters }): ItemCleanupPair<PromiseWrapper<OrderJson>> =>
//   logged('Query.order', () => fetchDisposable(`/orders/${parameters.id}`)),
// );
export const order = ({
  parameters,
}: {
  readonly parameters: { readonly id: string };
}): ItemCleanupPair<PromiseWrapper<OrderJson>> =>
  logged('Query.order', () => fetchDisposable(`/orders/${parameters.id}`));

// export const customer = iso(`
//   field Order.customer
// `)(({ self }): ItemCleanupPair<PromiseWrapper<string>> =>
//   logged('Order.customer', () => [mapPromiseWrapper(self, (o) => o.customer), () => {}]),
// );
export const customer = ({
  self,
}: {
  readonly self: Order;
}): ItemCleanupPair<PromiseWrapper<string>> =>
  logged('Order.customer', () => [
    mapPromiseWrapper(self, (o) => o.customer),
    () => {},
  ]);

// The price of one US dollar in `currency`. It does not read `self`, so its request starts when the field is
// constructed, in parallel with the order's.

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

/** The value of a line's item plan: the selection set `{ lineTotal }` on that line. */
export type LineItem = { readonly lineTotal: PromiseWrapper<number> };

// A list, handled entirely inside this field: loadEntrypoint constructs it once, like any other field, and does not
// know that its value is a list. Once the order resolves, the field runs loadEntrypoint on the item plan (the selection
// set under `lines`, in Order.subtotal's literal) once per line, with the line's product id and quantity as variables;
// the product fetches start in parallel, after the order's fetch ends. The item plan is hand-written; the compiler
// would generate it. The cleanup destroys every item plan that started; if the order never resolved, no item plan
// started and there is nothing to destroy.

// export const lines = iso(`
//   field Order.lines to Array<OrderLine>
// `)(({ self }): ItemCleanupPair<PromiseWrapper<ReadonlyArray<LineItem>>> =>
//   logged('Order.lines', () =>
//     chainDisposable(self, (o) => {
//       const items = o.lines.map(({ productId, quantity }) => loadEntrypoint(linePlan, { productId, quantity }));
//       return [
//         wrapResolvedValue(items.map(([item]) => item)),
//         () => items.forEach(([, cleanup]) => cleanup()),
//       ];
//     }),
//   ),
// );
export const lines = ({
  self,
}: {
  readonly self: Order;
}): ItemCleanupPair<PromiseWrapper<ReadonlyArray<LineItem>>> =>
  logged('Order.lines', () =>
    chainDisposable(self, (o) => {
      // `loadEntrypoint` returns `unknown`; the compiler would type the item plan's value.
      const items = o.lines.map(
        ({ productId, quantity }) =>
          loadEntrypoint(linePlan, {
            ['productId' as VariableName]: productId,
            ['quantity' as VariableName]: quantity,
          }) as ItemCleanupPair<LineItem>,
      );
      return [
        wrapResolvedValue<ReadonlyArray<LineItem>>(items.map(([item]) => item)),
        () => items.forEach(([, cleanup]) => cleanup()),
      ];
    }),
  );

// Waits for the list, then for every line's total.

// export const subtotal = iso(`
//   field Order.subtotal {
//     lines { lineTotal }
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<number>> =>
//   logged('Order.subtotal', () =>
//     chainDisposable(data.lines, (items) => [
//       mapPromiseWrapper(allPromiseWrappers(items.map((item) => item.lineTotal)), (lineTotals) => {
//         const subtotal = lineTotals.reduce((sum, lineTotal) => sum + lineTotal, 0);
//         log(`compute Order.subtotal = ${formatUsd(subtotal)}`);
//         return subtotal;
//       }),
//       () => {},
//     ]),
//   ),
// );
export const subtotal = ({
  data,
}: {
  readonly data: { readonly lines: PromiseWrapper<ReadonlyArray<LineItem>> };
}): ItemCleanupPair<PromiseWrapper<number>> =>
  logged('Order.subtotal', () =>
    chainDisposable(data.lines, (items) => [
      mapPromiseWrapper(
        allPromiseWrappers(items.map((item) => item.lineTotal)),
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
    ]),
  );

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
