/** An amount of money in the smallest unit of `currency` (cents for USD and EUR). */
export type Money = { readonly cents: number; readonly currency: string };

export function formatMoney({ cents, currency }: Money): string {
  return new Intl.NumberFormat('en-US', { style: 'currency', currency }).format(
    cents / 100,
  );
}

/** An amount in US cents, formatted. Order prices are in US dollars. */
export function formatUsd(cents: number): string {
  return formatMoney({ cents, currency: 'USD' });
}
