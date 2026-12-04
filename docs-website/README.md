# Website

This website is built using [Docusaurus](https://docusaurus.io/), a modern static website generator.

### Installation

```
$ yarn
```

### Local Development

```
$ yarn start
```

This command starts a local development server and opens up a browser window. Most changes are reflected live without having to restart the server.

### Build

```
$ yarn build
```

This command generates static content into the `build` directory and can be served using any static contents hosting service.

### Deployment

Done as part of GitHub actions.

### Pico demos

The gallery lives at `/pico/demos/`. The production build serves the Explorer at `/pico/demos/play/` and the four demos beneath it. The archive in `vendor/pico-demos.tar.gz` contains the public Vite output from visualizer revision `5987a73f1588b7e0330b96e7dde9a30d46d288ef`. To update it, run `pnpm install --frozen-lockfile && pnpm test && pnpm build` in the visualizer checkout. From that checkout, run the following command with the path to the Isograph checkout, then update the revision above.

```sh
COPYFILE_DISABLE=1 tar -czf /path/to/isograph/docs-website/vendor/pico-demos.tar.gz -C dist .
```

Run `pnpm build && pnpm serve` in `docs-website` to preview the demos and documentation together.
