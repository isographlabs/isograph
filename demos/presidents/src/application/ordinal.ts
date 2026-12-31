export function ordinal(value: number): string {
  const lastTwoDigits = value % 100;
  if (lastTwoDigits >= 11 && lastTwoDigits <= 13) {
    return `${value}th`;
  }
  const suffixes: { readonly [lastDigit: number]: string } = {
    1: 'st',
    2: 'nd',
    3: 'rd',
  };
  return `${value}${suffixes[value % 10] ?? 'th'}`;
}
