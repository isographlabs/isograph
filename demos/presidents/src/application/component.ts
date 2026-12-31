import type { ReactNode } from 'react';
import type { TermId } from '../__isograph/types';

export type Component<TProps> = (props: TProps) => ReactNode;

export type SelectPresident = (termId: TermId) => void;

export type SelectProps = {
  readonly onSelect: SelectPresident;
};
