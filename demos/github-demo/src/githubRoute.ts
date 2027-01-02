declare const githubHrefBrand: unique symbol;
declare const githubLoginBrand: unique symbol;
declare const githubRepositoryNameBrand: unique symbol;
declare const githubNameWithOwnerBrand: unique symbol;
export type GithubNameWithOwner = string & {
  readonly [githubNameWithOwnerBrand]: true;
};
declare const githubNumberBrand: unique symbol;

export type GithubHref = string & { readonly [githubHrefBrand]: true };
export type GithubLogin = string & { readonly [githubLoginBrand]: true };
export type GithubRepositoryName = string & {
  readonly [githubRepositoryNameBrand]: true;
};
export type GithubNumber = number & { readonly [githubNumberBrand]: true };
type Repository = {
  readonly owner: GithubLogin;
  readonly name: GithubRepositoryName;
};
type GithubRoute =
  | { readonly kind: 'GithubRoute.Home' }
  | { readonly kind: 'GithubRoute.Profile'; readonly login: GithubLogin }
  | (Repository & {
      readonly kind:
        | 'GithubRoute.Repository'
        | 'GithubRoute.Issues'
        | 'GithubRoute.Pulls'
        | 'GithubRoute.People';
    })
  | (Repository & {
      readonly kind: 'GithubRoute.Issue' | 'GithubRoute.PullRequest';
      readonly number: GithubNumber;
    });

export function githubHref(path: string): GithubHref {
  return path as GithubHref;
}

export const githubHomeHref = githubHref('/');

export function githubProfileHref(login: GithubLogin): GithubHref {
  return githubHref(`/users/${login}`);
}

export function githubRepositoryHref(
  owner: GithubLogin,
  name: GithubRepositoryName,
): GithubHref {
  return githubHref(`/repos/${owner}/${name}`);
}

export function githubFullNameHref(
  nameWithOwner: GithubNameWithOwner,
): GithubHref {
  return githubHref(`/repos/${nameWithOwner}`);
}

function validLogin(text: string | undefined): text is GithubLogin {
  return text != null && /^[a-z\d](?:[a-z\d_-]*[a-z\d])?$/i.test(text);
}

function validRepositoryName(
  text: string | undefined,
): text is GithubRepositoryName {
  return (
    text != null && /^[\w.-]+$/.test(text) && text !== '.' && text !== '..'
  );
}

export function parseGithubRoute(path: string): GithubRoute | null {
  if (path === '/') return { kind: 'GithubRoute.Home' };
  if (!path.startsWith('/')) return null;
  let parts: ReadonlyArray<string>;
  try {
    parts = path.slice(1).replace(/\/$/, '').split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
  const [prefix, owner, name, section, item] = parts;
  if (!validLogin(owner)) return null;
  if (prefix === 'users' && parts.length === 2)
    return { kind: 'GithubRoute.Profile', login: owner };
  if (prefix !== 'repos' || !validRepositoryName(name)) return null;
  if (parts.length === 3)
    return { kind: 'GithubRoute.Repository', owner, name };
  if (parts.length === 4) {
    switch (section) {
      case undefined:
        return null;
      case 'issues':
        return { kind: 'GithubRoute.Issues', owner, name };
      case 'pulls':
        return { kind: 'GithubRoute.Pulls', owner, name };
      case 'people':
        return { kind: 'GithubRoute.People', owner, name };
      default:
        return null;
    }
  }
  if (
    parts.length !== 5 ||
    item == null ||
    !/^[1-9]\d*$/.test(item) ||
    Number(item) > 2147483647
  )
    return null;
  const number = Number(item) as GithubNumber;
  if (section === 'issues')
    return { kind: 'GithubRoute.Issue', owner, name, number };
  if (section === 'pull')
    return { kind: 'GithubRoute.PullRequest', owner, name, number };
  return null;
}

export function githubDestinationHref(href: string): GithubHref | null {
  let url: URL;
  try {
    url = new URL(href);
  } catch {
    return null;
  }
  if (
    (url.origin !== 'https://github.com' &&
      url.origin !== 'http://github.com') ||
    url.username !== '' ||
    url.password !== '' ||
    url.search !== '' ||
    url.hash !== ''
  )
    return null;
  return fromGithubPath(url.pathname);
}

function fromGithubPath(path: string): GithubHref | null {
  if (path === '/') return githubHomeHref;
  const suffix = path.replace(/\/$/, '');
  const href = githubHref(
    (suffix.indexOf('/', 1) < 0 ? '/users' : '/repos') + suffix,
  );
  return parseGithubRoute(href) == null ? null : href;
}
