export function hasGithubLoginHint() {
  return document.cookie
    .split(';')
    .some((cookie) => cookie.trimStart() === '__Host-logged-in=1');
}

export function readGithubLoginMessage() {
  switch (window.location.hash) {
    case '#login-canceled':
      return 'You canceled the login.';
    case '#login-failed':
      return 'GitHub login failed. Please try again.';
    case '#login-not-set-up':
      return 'GitHub login is not configured.';
    default:
      return null;
  }
}

export async function logoutGithubSession() {
  try {
    const response = await fetch('/logout', {
      method: 'POST',
      redirect: 'manual',
    });
    return response.type === 'opaqueredirect' && !hasGithubLoginHint();
  } catch {
    return false;
  }
}
