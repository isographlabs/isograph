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

Done as part of GitHub actions. Except on `main` and for tags, the build runs with `DOCS_SITE_URL=https://i2.isograph.dev/`, which sets the site's `url` and turns on `noIndex`. For a push to `i2`, the `Deploy i2 website` job force-pushes the output to the `main` branch of `isographlabs/i2-site`. GitHub Pages serves that branch at https://i2.isograph.dev/.

### iso literals

The colors of `iso` literals come from the compiler, through `@isograph/prism`. `pnpm build` and `pnpm start` first build the compiler with Cargo, and that package. The remark plugin in `plugins/isoTokens.ts` runs `isograph tokens` for each code block of a Markdown file. The front page has its code in Markdown files too, `src/pages/_petCard.mdx` and `src/pages/_loadPetPage.mdx`. Docusaurus keeps the pages of earlier builds in a cache. `pnpm clear` deletes it after a change of the tokens in the compiler.

### Pico demos

The gallery lives at `/pico/demos/`. The production build serves the Explorer at `/pico/demos/play/` and the four demos beneath it. The archive in `vendor/pico-demos.tar.gz` contains the public Vite output from visualizer revision `f74d4bf74e294668fde249ab6bfc4bf8c867be10`. To update it, run `pnpm install --frozen-lockfile && pnpm test && pnpm build` in the visualizer checkout. From that checkout, run the following command with the path to the Isograph checkout, then update the revision above.

```sh
COPYFILE_DISABLE=1 tar -czf /path/to/isograph/docs-website/vendor/pico-demos.tar.gz -C dist .
```

The Docusaurus build extracts the archive and adds static social preview tags to the demo pages. The gallery and these tags use the titles and descriptions from `src/data/picoDemos.ts`.

### Presidents demo

`pnpm build` compiles the libraries in `libs/`, then builds `demos/presidents` with Vite into `build/demos/presidents`, with `/demos/presidents/` as the base of its asset URLs. The production build serves the demo at `/demos/presidents/`. The page `docs/presidents-demo.md` links to it. `pnpm start` does not build or serve the demo, so that link leads to a missing page there.

The demo needs the WASM file of the Babel plugin. Run `pnpm --filter @isograph/babel-plugin build` before `pnpm build`.

Run `pnpm build && pnpm serve` in `docs-website` to preview the demos and documentation together.
