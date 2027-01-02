import type { GithubSource } from './githubViewData';
export const loaderSource = {
  href: new URL('./loadGithubPage.ts', import.meta.url),
  label: 'Download the retained entrypoint loader',
  download: true,
} satisfies GithubSource;
export const destinationSources = {
  'GithubDestination.Repository': new URL(
    './githubRepositoryDestination.tsx',
    import.meta.url,
  ),
  'GithubDestination.Profile': new URL(
    './githubProfileDestination.tsx',
    import.meta.url,
  ),
  'GithubDestination.PullRequest': new URL(
    './githubPullRequestDestination.tsx',
    import.meta.url,
  ),
  'GithubDestination.Issue': new URL(
    './githubIssueDestination.tsx',
    import.meta.url,
  ),
};
export const generatedRequests = {
  'GithubDestination.Profile': new URL(
    './__isograph/plugins/graphql/requests/Query_b3fe932bb00fa915.ts',
    import.meta.url,
  ),
  'GithubDestination.Repository': new URL(
    './__isograph/plugins/graphql/requests/Query_1095b5ed931747e8.ts',
    import.meta.url,
  ),
  'GithubDestination.Issue': new URL(
    './__isograph/plugins/graphql/requests/Query_bbaa9703ae45c9ef.ts',
    import.meta.url,
  ),
  'GithubDestination.PullRequest': new URL(
    './__isograph/plugins/graphql/requests/Query_01d25fbf27d9b91d.ts',
    import.meta.url,
  ),
};
