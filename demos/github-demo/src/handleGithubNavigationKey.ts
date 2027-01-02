export function handleGithubNavigationKey(event: KeyboardEvent) {
  if (
    event.defaultPrevented ||
    event.isComposing ||
    event.metaKey ||
    event.altKey ||
    event.ctrlKey
  )
    return;
  const target = event.target;
  if (!(target instanceof HTMLElement)) return;
  const filter = document.querySelector<HTMLInputElement>(
    '[data-github-filter]:not([hidden], [hidden] *)',
  );
  const editing =
    target.isContentEditable || target.matches('input, textarea, select');
  if (event.key === '/' && !editing) {
    if (filter == null) return;
    event.preventDefault();
    filter.focus();
    return;
  }
  if (filter == null || (editing && target !== filter)) return;
  if (event.key !== 'Enter' && event.key !== 'j' && event.key !== 'k') return;
  if (event.key !== 'Enter' && editing) return;
  if (
    event.key === 'Enter' &&
    target.closest('a, button, summary, [role="button"]') != null
  )
    return;
  const rows = Array.from(
    document.querySelectorAll<HTMLAnchorElement>(
      '[data-github-row]:not([hidden], [hidden] *)',
    ),
  );
  if (rows.length === 0) return;
  event.preventDefault();
  const index = rows.findIndex((row) => row.hasAttribute('data-selected'));
  if (event.key === 'Enter') {
    rows[Math.max(index, 0)]?.click();
    return;
  }
  const next =
    event.key === 'j'
      ? Math.min(index + 1, rows.length - 1)
      : index === -1
        ? rows.length - 1
        : Math.max(index - 1, 0);
  rows[next]?.focus();
}
