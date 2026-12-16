import type { ReactNode } from 'react';

/** The value of a field that renders: a React component, opaque to Isograph. */
export type Component<TProps> = (props: TProps) => ReactNode;

/** Puts the president with that number on show in the Gallery. */
export type SelectPresident = (number: number) => void;

/** The props of a component that can put a president on show. */
export type SelectProps = {
  readonly onSelect: SelectPresident;
};

/** The props of the page of every view. */
export type PageProps = SelectProps & {
  /** The number of the president on show. */
  readonly selected: number;
};
