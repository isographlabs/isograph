// Query.OrderSummary, the entrypoint's field, converted by hand like the fields in Order.ts. Its value is the summary
// text, computed once the order's record arrives and every value it selects on the order resolves.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { FieldMap, PromiseWrapper } from '@isograph/runtime';
import { log, logged } from './log.ts';
import { formatMoney, formatUsd, type Money } from './money.ts';
import {
  allPromiseWrappers,
  chainDisposable,
  mapNonNullablePromiseWrapper,
  mapPromiseWrapper,
} from './promiseHelpers.ts';

// `data.order` is what order's map returned for the braces under `order`: a PromiseWrapper of that selection set.

// export const OrderSummary = iso(`
//   field Query.OrderSummary {
//     order(id: $orderId) {
//       customer
//       subtotal
//       tax
//       total
//       convertedTotal(currency: "EUR")
//     }
//   }
// `)(
//   ({
//     data,
//   }: {
//     readonly data: {
//       readonly order: PromiseWrapper<{
//         readonly customer: string;
//         readonly subtotal: PromiseWrapper<number>;
//         readonly tax: PromiseWrapper<number>;
//         readonly total: PromiseWrapper<number>;
//         readonly convertedTotal: PromiseWrapper<Money>;
//       }>;
//     };
//   }): ItemCleanupPair<FieldMap<string>> =>
//     logged('Query.OrderSummary', () => {
//       const [summary, dispose] = chainDisposable(data.order, (order) => [
//         mapPromiseWrapper(
//           allPromiseWrappers([
//             order.subtotal,
//             order.tax,
//             order.total,
//             order.convertedTotal,
//           ]),
//           ([subtotal, tax, total, convertedTotal]) => {
//             log('compute Query.OrderSummary');
//             return `Order for ${order.customer}: subtotal ${formatUsd(subtotal)}, tax ${formatUsd(tax)}, total ${formatUsd(total)} (${formatMoney(convertedTotal)})`;
//           },
//         ),
//         () => {},
//       ]);
//       return [mapNonNullablePromiseWrapper(summary, summary), dispose];
//     }),
// );
export const OrderSummary = ({
  data,
}: {
  readonly data: {
    readonly order: PromiseWrapper<{
      readonly customer: string;
      readonly subtotal: PromiseWrapper<number>;
      readonly tax: PromiseWrapper<number>;
      readonly total: PromiseWrapper<number>;
      readonly convertedTotal: PromiseWrapper<Money>;
    }>;
  };
}): ItemCleanupPair<FieldMap<string>> =>
  logged('Query.OrderSummary', () => {
    const [summary, dispose] = chainDisposable(data.order, (order) => [
      mapPromiseWrapper(
        allPromiseWrappers([
          order.subtotal,
          order.tax,
          order.total,
          order.convertedTotal,
        ]),
        ([subtotal, tax, total, convertedTotal]) => {
          log('compute Query.OrderSummary');
          return `Order for ${order.customer}: subtotal ${formatUsd(subtotal)}, tax ${formatUsd(tax)}, total ${formatUsd(total)} (${formatMoney(convertedTotal)})`;
        },
      ),
      () => {},
    ]);
    return [mapNonNullablePromiseWrapper(summary, summary), dispose];
  });
