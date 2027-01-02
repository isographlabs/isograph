import type { ChangeEvent } from 'react';
import {
  useGithubNavigationContext,
  type GithubNavigation,
} from './GithubNavigationContext';
import './githubListFilter.css';

function changeFilter(
  navigation: GithubNavigation,
  event: ChangeEvent<HTMLInputElement>,
) {
  navigation.setFilter(event.currentTarget.value);
}

export function GithubListFilter({ label }: { readonly label: string }) {
  const navigation = useGithubNavigationContext();
  return (
    <label className="github-list-filter">
      <span>{label}</span>
      <input
        type="search"
        data-github-filter
        value={navigation.filter}
        aria-keyshortcuts="/"
        onChange={changeFilter.bind(null, navigation)}
      />
    </label>
  );
}
