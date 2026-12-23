import type { ReactNode } from 'react';
import type { TermNumber } from '../__isograph/types';

/** The value of a field that renders: a React component, opaque to Isograph. */
export type Component<TProps> = (props: TProps) => ReactNode;

/** Puts the president with that number on show in the Gallery. */
export type SelectPresident = (termNumber: TermNumber) => void;

export type SelectProps = {
  readonly onSelect: SelectPresident;
};
