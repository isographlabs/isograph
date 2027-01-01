# A read-only GitHub browser

## Your repositories

You sign in with GitHub on the [Isograph demo](https://isograph-github-demo.isograph-github-demo.workers.dev/). The browser uses the demo’s existing session for GraphQL requests.

`/` lists your public repositories and the private repositories you grant the app access to. The search key `/` focuses the filter. You can search by owner or name, move with `j` and `k`, and press `Enter` to open a repository.

## Repository

`/repos/isographlabs/isograph` shows the repository description and links to `issues`, `pulls` and `people`. Each list has its own URL, search and keyboard navigation. Isograph loads the next page as you scroll.

## Issue or pull request

`/repos/owner/repo/issues/42` and `/repos/owner/repo/pull/42` show the description and comments. You can follow links between issues and PRs or open an author’s profile.

## User

`/users/rbalicki2` shows the user’s profile and repositories. Back returns you to the comment you followed. Forward reopens the profile. Each history entry restores its filter, selected row and scroll position. Reloading a URL or opening it in a new tab works from any screen.

## How it works

Hovering over a link or focusing it with the keyboard starts loading the destination. Opening the link reuses that request. The page shows fields already in the shared GraphQL store while missing fields load.

The `Show how Isograph works` switch reveals short explanations beside the feature they describe. `Why was this ready?` shows the prefetch and the component that reused it. On a profile, `Where did this name come from?` shows the shared user record, selection and generated TypeScript. Turning the switch off hides every explanation.
