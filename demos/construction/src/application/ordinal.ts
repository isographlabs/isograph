/** 1 gives "1st", 2 gives "2nd", 11 gives "11th", 23 gives "23rd". */
export function ordinal(number: number): string {
  const lastTwoDigits = number % 100;
  if (lastTwoDigits >= 11 && lastTwoDigits <= 13) {
    return `${number}th`;
  }
  const suffixes: { readonly [lastDigit: number]: string } = {
    1: 'st',
    2: 'nd',
    3: 'rd',
  };
  return `${number}${suffixes[number % 10] ?? 'th'}`;
}
