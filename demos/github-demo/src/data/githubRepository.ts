import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const RepositoryDescription = iso(
  `
    field Repository.RepositoryDescription => Cell* Result* Async* {
      description
    }
  `,
)(githubSelectedData);

export const RepositoryOverview = iso(`
  field Root.RepositoryOverview(
    owner: String
    name: String
  ) => Cell* Result* Async* Option* {
    repository(Option.Some(true), name, owner) {
      id
      nameWithOwner
      isPrivate
      stargazerCount
      repositoryDescription: RepositoryDescription
    }
  }
`)(githubSelectedData);

export const githubRepository = iso(
  `fn(owner: String, name: String) => RepositoryOverview(owner, name)`,
);
