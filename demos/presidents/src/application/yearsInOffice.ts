import type { Term } from '../__isograph/types';

export function yearsInOffice({ start, end }: Term): string {
  return start === end ? String(start) : `${start}–${end}`;
}
