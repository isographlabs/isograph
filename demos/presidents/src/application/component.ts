import type { ReactNode } from 'react';
import type { PresidentNumber } from '../__isograph/types';

/** The value of a field that renders: a React component, opaque to Isograph. */
export type Component<TProps> = (props: TProps) => ReactNode;

/** Puts the president with that number on show in the Gallery. */
export type SelectPresident = (presidentNumber: PresidentNumber) => void;

export type SelectProps = {
  readonly onSelect: SelectPresident;
};
