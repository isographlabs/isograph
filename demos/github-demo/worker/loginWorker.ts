import {
  githubHomeHref,
  githubHref,
  parseGithubRoute,
} from '../src/githubRoute';

type Env = {
  readonly GITHUB_CLIENT_ID: string;
  readonly GITHUB_CLIENT_SECRET: string;
};

type Tokens = {
  readonly access_token: string;
  readonly expires_in: number;
  readonly refresh_token: string;
  readonly refresh_token_expires_in: number;
};

const loginCookie = '__Host-login';
const accessCookie = '__Host-access';
const refreshCookie = '__Host-refresh';
/** The page reads this cookie. It contains no secret. */
const loggedInCookie = '__Host-logged-in';

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const isFromPage = request.headers.get('origin') === url.origin;
    switch (`${request.method} ${url.pathname}`) {
      case 'GET /login':
        return startLogin(url, env);
      case 'GET /callback':
        return finishLogin(request, url, env);
      case 'POST /graphql':
        return isFromPage
          ? sendQuery(request, env)
          : new Response(null, { status: 403 });
      case 'POST /logout':
        return isFromPage
          ? respond(303, { location: '/' }, clearedSession)
          : new Response(null, { status: 403 });
      default:
        return new Response('Not found', { status: 404 });
    }
  },
};

async function startLogin(url: URL, env: Env) {
  if (
    (env.GITHUB_CLIENT_ID ?? '') === '' ||
    (env.GITHUB_CLIENT_SECRET ?? '') === ''
  ) {
    return respond(302, { location: '/#login-not-set-up' }, []);
  }
  const state = randomText();
  const verifier = randomText();
  const destination = loginDestination(url.searchParams.get('returnTo'));
  const challenge = await crypto.subtle.digest(
    'SHA-256',
    new TextEncoder().encode(verifier),
  );
  const query = new URLSearchParams({
    client_id: env.GITHUB_CLIENT_ID,
    redirect_uri: `${url.origin}/callback`,
    state,
    code_challenge: base64Url(new Uint8Array(challenge)),
    code_challenge_method: 'S256',
  });
  return respond(
    302,
    { location: `https://github.com/login/oauth/authorize?${query}` },
    // GitHub sends the visitor back, and a `Strict` cookie would be missing.
    [
      cookie(
        loginCookie,
        `${state}.${verifier}.${encodeURIComponent(destination)}`,
        600,
        'HttpOnly; SameSite=Lax',
      ),
    ],
  );
}

async function finishLogin(request: Request, url: URL, env: Env) {
  const [state, verifier, ...destinationParts] =
    readCookie(request, loginCookie)?.split('.') ?? [];
  const failureLocation = { location: '/#login-failed' };
  if (state == null || state !== url.searchParams.get('state')) {
    return respond(302, failureLocation, []);
  }
  const clearedLogin = cookie(loginCookie, '', 0, 'HttpOnly; SameSite=Lax');
  const failed = () => respond(302, failureLocation, [clearedLogin]);
  if (verifier == null) return failed();
  if (url.searchParams.get('error') === 'access_denied') {
    return respond(302, { location: '/#login-canceled' }, [clearedLogin]);
  }
  try {
    const destination = loginDestination(
      decodeURIComponent(destinationParts.join('.')),
    );
    const tokens = await requestTokens(env, {
      code: url.searchParams.get('code') ?? '',
      redirect_uri: `${url.origin}/callback`,
      code_verifier: verifier,
    });
    return tokens == null
      ? failed()
      : respond(302, { location: destination }, [
          clearedLogin,
          ...session(tokens),
        ]);
  } catch {
    return failed();
  }
}

function loginDestination(path: string | null) {
  return path != null && parseGithubRoute(path) != null
    ? githubHref(path)
    : githubHomeHref;
}

async function sendQuery(request: Request, env: Env) {
  let accessToken = readCookie(request, accessCookie);
  let newCookies: ReadonlyArray<string> = [];
  if (accessToken == null) {
    const refreshToken = readCookie(request, refreshCookie);
    const tokens =
      refreshToken == null
        ? null
        : await requestTokens(env, {
            grant_type: 'refresh_token',
            refresh_token: refreshToken,
          });
    if (tokens == null) {
      return respond(401, {}, clearedSession);
    }
    accessToken = tokens.access_token;
    newCookies = session(tokens);
  }
  const response = await fetch('https://api.github.com/graphql', {
    method: 'POST',
    headers: {
      authorization: `Bearer ${accessToken}`,
      'content-type': 'application/json',
      'user-agent': 'isograph-github-demo',
    },
    body: await request.text(),
  });
  if (response.status === 401) {
    return respond(401, {}, clearedSession);
  }
  return respond(
    response.status,
    { 'content-type': 'application/json' },
    newCookies,
    response.body,
  );
}

/** GitHub answers with the status 200 and an `error` if it has no tokens. */
async function requestTokens(
  env: Env,
  parameters: { readonly [name: string]: string },
): Promise<Tokens | null> {
  const response = await fetch('https://github.com/login/oauth/access_token', {
    method: 'POST',
    headers: { accept: 'application/json' },
    body: new URLSearchParams({
      client_id: env.GITHUB_CLIENT_ID,
      client_secret: env.GITHUB_CLIENT_SECRET,
      ...parameters,
    }),
  });
  const body = (await response.json()) as Tokens | { readonly error: string };
  return 'error' in body ? null : body;
}

function session(tokens: Tokens) {
  const { expires_in, refresh_token_expires_in } = tokens;
  return [
    cookie(
      accessCookie,
      tokens.access_token,
      expires_in,
      'HttpOnly; SameSite=Strict',
    ),
    cookie(
      refreshCookie,
      tokens.refresh_token,
      refresh_token_expires_in,
      'HttpOnly; SameSite=Strict',
    ),
    cookie(loggedInCookie, '1', refresh_token_expires_in, 'SameSite=Strict'),
  ];
}

const clearedSession = [
  cookie(accessCookie, '', 0, 'HttpOnly; SameSite=Strict'),
  cookie(refreshCookie, '', 0, 'HttpOnly; SameSite=Strict'),
  cookie(loggedInCookie, '', 0, 'SameSite=Strict'),
];

function cookie(name: string, value: string, maxAge: number, rest: string) {
  return `${name}=${value}; Path=/; Secure; Max-Age=${maxAge}; ${rest}`;
}

function readCookie(request: Request, name: string) {
  return request.headers
    .get('cookie')
    ?.split('; ')
    .find((entry) => entry.startsWith(`${name}=`))
    ?.slice(name.length + 1);
}

function respond(
  status: number,
  headers: { readonly [name: string]: string },
  cookies: ReadonlyArray<string>,
  body: BodyInit | null = null,
) {
  const allHeaders = new Headers(headers);
  for (const value of cookies) {
    allHeaders.append('set-cookie', value);
  }
  return new Response(body, { status, headers: allHeaders });
}

function randomText() {
  return base64Url(crypto.getRandomValues(new Uint8Array(32)));
}

function base64Url(bytes: Uint8Array) {
  return btoa(String.fromCharCode(...bytes))
    .replaceAll('+', '-')
    .replaceAll('/', '_')
    .replaceAll('=', '');
}
