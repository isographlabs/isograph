import type { ReactNode } from 'react';
import type { TermId } from '../__isograph/types';

/** The value of a field that renders: a React component, opaque to Isograph. */
export type Component<TProps> = (props: TProps) => ReactNode;

/** Puts the president of that term on show in the Gallery. */
export type SelectPresident = (termId: TermId) => void;

export type SelectProps = {
  readonly onSelect: SelectPresident;
};
