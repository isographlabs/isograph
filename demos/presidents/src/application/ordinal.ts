/** 1 gives "1st", 2 gives "2nd", 11 gives "11th", 23 gives "23rd". */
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
