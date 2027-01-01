# Quickstart guide

This page shows how to run an app that uses Isograph, how to change it, and what a project of your own needs.

:::warning
The version of Isograph that these pages describe is named i2, and it is not published. The packages `@isograph/runtime`, `@isograph/react`, `@isograph/react-disposable-state` and `@isograph/disposable-types` are marked as private in the repository. The packages `@isograph/react` and `@isograph/compiler` on npm contain an older version, which is based on GraphQL and does not work with these pages. For now, you can use i2 only inside its repository.
:::

## Get the repository

You need these programs:

- Git
- the latest stable version of Rust, from [rustup](https://rustup.rs/)
- Node 24.12.0 and pnpm 10.15.0, for example from [mise](https://mise.jdx.dev/), which reads both versions from the file `mise.toml` in the repository

i2 is on the branch `i2`:

```sh
git clone --branch i2 https://github.com/isographlabs/isograph.git
cd isograph
pnpm install
```

## Build the compiler

```sh
cargo build --bin isograph --bin isograph-test-plugin
```

The compiler is `target/debug/isograph`. `target/debug/isograph-test-plugin` is the compiler with a plugin that defines the field `Root.silly` and logs the calls of each `fn`. The presidents demo uses this program. Add the folder `target/debug` to your `PATH`, or write the path of the program in each command.

## Build the Babel plugin

A bundler needs [the Babel plugin](./how-isograph-works/babel-plugin.md) to replace the `iso` calls. The plugin contains Rust code, which these commands build:

```sh
rustup target add wasm32-unknown-unknown
pnpm --filter @isograph/babel-plugin build
```

## Run the presidents demo

The [presidents demo](./presidents-demo.md) is a React app in the folder `demos/presidents`. Start the compiler for it, and then the development server:

```sh
target/debug/isograph-test-plugin start --config demos/presidents/isograph.config.json
pnpm --filter presidents-demo dev
```

Open the address that Vite prints, which is `http://localhost:5173/` if the port is free.

The compiler runs in the background. It writes the generated files into `demos/presidents/src/__isograph`.

## Change the demo

This change adds the initials of a president to each card. Create the file `demos/presidents/src/application/components/Initials.ts`:

```ts
import { iso } from '../../__isograph/iso';

export const initials = iso(`
  field President.initials => {
    name
  }
`)(({ data }) =>
  data
    .getUnsafe()
    .name.split(' ')
    .map((word) => word.charAt(0))
    .join(''),
);
```

The file declares a field on the type `President`. When you save it, the compiler adds the types of the field to the generated files.

`Card.tsx` in the same folder selects `president`, and in the arm `Ok` of `fetch` it selects `Portrait`, `name` and `luckyNumber` of the president. Add `initials` to them:

```text
president {
  match fetch {
    Pending => {}
    Ready => match {
      Err => {}
      Ok => {
        Portrait
        name
        initials
        luckyNumber
      }
    }
  }
}
```

After you save the file, TypeScript knows that `president.initials` is a string. Render it next to the name:

```tsx
<span className="card-name">
  {president.name} ({president.initials})
</span>
```

The Gallery now shows the initials on the cards of the predecessor and the successor. If you make a mistake in a literal, this command prints the error:

```sh
target/debug/isograph-test-plugin errors --config demos/presidents/isograph.config.json
```

To see errors, completion and hover in the editor, set up the extension for [VS Code](./development-workflow.md#the-vs-code-extension) or [Zed](./development-workflow.md#the-zed-extension).

When you are done, stop the compiler:

```sh
target/debug/isograph-test-plugin stop --config demos/presidents/isograph.config.json
```

## Start a project of your own

Because the packages are private, the project has to be in the repository. Each folder in `demos` is a package of the pnpm workspace. Create a folder there, for example `demos/my-app`, and copy these files of `demos/presidents` into it:

- `package.json`. Change the `name`, and change the script `iso` to `../../target/debug/isograph`. The entries with `workspace:*` refer to the packages in the folder `libs`.
- `isograph.config.json`. Remove the key `plugins`, because `isograph` does not have the [plugin](./plugins/writing-a-plugin.md) `test`. [The config page](./isograph-config.md) describes it.
- `vite.config.ts`. It adds [the Babel plugin](./how-isograph-works/babel-plugin.md) to Vite.
- `tsconfig.json`

The other files come from these pages. The title of each code block is the path of the file.

- [Types and fields](./fields.md) has `src/data/pets.iso`.
- [Fetching data](./external-data-sources.md) has `src/data/request.ts`, `src/data/requests.ts`, `src/data/promisedRecord.ts` and `src/ReadPromiseWrapper.tsx`.
- [The introduction](./index.md) has `src/pets/Avatar.tsx`, `src/pets/PetCard.tsx`, `src/pets/PetPage.tsx` and `src/main.tsx`.

Write an `index.html` that loads the app:

```html
<!doctype html>
<div id="root"></div>
<script type="module" src="/src/main.tsx"></script>
```

The app requests the pet from `/api/pets/p1`. You have no server yet, so write the response into the file `public/api/pets/p1`, whose name has no extension. Vite serves the files in `public`.

```json
{
  "id": "p1",
  "name": "Henry",
  "photoUrl": "/henry.jpg",
  "tagline": "Likes long walks",
  "stay": { "kind": "Stay.AtHome", "value": null },
  "owner": { "kind": "Option.None", "value": null }
}
```

You can add a picture as `public/henry.jpg`. Without it, the browser shows the name in its place.

Install the packages, start the compiler and start the development server. The last command uses the `name` in your `package.json`, which is `my-app` here:

```sh
pnpm install
target/debug/isograph start --config demos/my-app/isograph.config.json
pnpm --filter my-app dev
```

The page shows a button with the photo and the name of the pet. Before you run `vite build` for the first time, run `pnpm compile-libs` in the root of the repository, because the build uses the compiled packages in `libs`.

## Allow imports with a TypeScript extension

The generated files import your source files with their extension, for example `'../../pets/PetPage.tsx'`. TypeScript accepts such an import of a value only with a setting in the `compilerOptions` of your `tsconfig.json`. Which one depends on whether `tsc` writes the JavaScript of your project:

- If a bundler such as Vite does, `tsc` only checks types, and `noEmit` is `true`. Add [`allowImportingTsExtensions`](https://www.typescriptlang.org/tsconfig/#allowImportingTsExtensions). The `tsconfig.json` of the presidents demo has both settings:

  ```json
  {
    "compilerOptions": {
      "noEmit": true,
      "allowImportingTsExtensions": true
    }
  }
  ```

- If `tsc` does, add [`rewriteRelativeImportExtensions`](https://www.typescriptlang.org/tsconfig/#rewriteRelativeImportExtensions) instead. TypeScript then accepts these imports and writes `'../../pets/PetPage.js'` into the JavaScript. It needs TypeScript 5.7 or later. TypeScript does not accept `allowImportingTsExtensions` in a project that writes JavaScript.

  ```json
  {
    "compilerOptions": {
      "rewriteRelativeImportExtensions": true
    }
  }
  ```

## Next steps

- [Types and fields](./fields.md) and the pages after it explain the language.
- [The workflow page](./workflow.md) lists the commands of the compiler.
- [Troubleshooting](./troubleshooting.md) lists common errors.
- You can ask questions in the [Discord](https://discord.gg/qcHUxb6deQ).
