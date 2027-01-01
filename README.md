# Isograph

Isograph is a framework for TypeScript apps that are built from many small parts, such as React components. Each part is a field. It lists the data and the other fields that it needs. Isograph constructs those fields first and passes everything in.

- Read the [introduction](./docs-website/docs/index.md) and the [quickstart guide](./docs-website/docs/quickstart.md).
- Join the [Discord](https://discord.gg/qcHUxb6deQ).
- [Follow the official Twitter account](https://twitter.com/isographlabs).

This branch, `i2`, contains a version of Isograph that is not published. The packages `@isograph/react` and `@isograph/compiler` on npm contain an older version, which is based on GraphQL and does not work with the code and the docs of this branch.

## Example

This is a React component that shows the photo of a pet:

```tsx
export const Avatar = iso(`
  field Pet.Avatar => {
    name
    photoUrl
  }
`)(({ data }) => {
  return function AvatarComponent() {
    const { name, photoUrl } = useCell(data);
    return <img src={photoUrl} alt={name} width={48} />;
  };
});
```

The literal declares a field named `Avatar` on the type `Pet`. The braces say that `Avatar` needs `name` and `photoUrl` of the same pet. The function after the literal constructs the value of the field. Here the value is a React component, but it can be anything, such as a string, a function or a promise.

Another component selects `Avatar` like any other field of a pet:

```tsx
export const PetCard = iso(`
  field Pet.PetCard => {
    Avatar
    name
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const { Avatar, name } = useCell(data);
    return (
      <div>
        <Avatar />
        {name}
      </div>
    );
  };
});
```

`PetCard` does not import `Avatar`, does not know what `Avatar` selects, and cannot read it. When `Avatar` needs another field, only the file of `Avatar` changes.

A page is a field on the type `Root`. A literal that starts with `fn` gives you a function that constructs the page and every field that it needs:

```tsx
const loadPetPage = iso(`fn(id: PetId) => PetPage(id)`);

const [PetPage, cleanup] = loadPetPage({}, brand<PetId>('p1'));
```

The first argument is the object of [globals](./docs-website/docs/parameters.md#globals), the values that the app passes once for the whole page. The arguments for the parameters of the `fn` follow. `cleanup` cleans up every field that the call constructed.

Isograph does not send requests. A field is a function that you write, and that function can call any API. [Fetching data](./docs-website/docs/external-data-sources.md) shows how.

## The parts

- The compiler reads the `iso` literals in the source files, checks them, and writes TypeScript files into a folder named `__isograph`. It is written in Rust and is in [`crates`](./crates).
- A plugin for [Babel](./libs/isograph-babel-plugin) or [SWC](./crates/swc_isograph_plugin) replaces the `iso` calls when the app is built.
- The runtime, [`@isograph/runtime`](./libs/isograph-runtime), constructs fields from the generated files. [`@isograph/react`](./libs/isograph-react) adds hooks for React.
- The extensions for [VS Code](./vscode-extension) and [Zed](./zed-extension) show errors, completion, hover and go to definition inside `iso` literals.

## Run the demo

The [presidents demo](./docs-website/docs/presidents-demo.md) is a React app in [`demos/presidents`](./demos/presidents). The [quickstart guide](./docs-website/docs/quickstart.md) lists the programs that you need. These commands build Isograph and start the demo:

```sh
pnpm install
cargo build --bin isograph-test-plugin
rustup target add wasm32-unknown-unknown
pnpm --filter @isograph/babel-plugin build
target/debug/isograph-test-plugin start --config demos/presidents/isograph.config.json
pnpm --filter presidents-demo dev
```

## Work on Isograph

- [Development workflow](./docs-website/docs/development-workflow.md) describes the commands for a change of the compiler, the libs or the extensions.
- The [mental model](./docs-website/docs/design-docs/mental-model.md) defines each term.
- The other [design docs](./docs-website/docs/design-docs) contain the standards for the code.

## Talks and articles about the older version

- The talks at GraphQL Conf in [2024](https://www.youtube.com/watch?v=sf8ac2NtwPY) and [2023](https://www.youtube.com/watch?v=gO65JJRqjuc)
- [The developer experience of using Isograph](https://www.youtube.com/watch?v=f1nfXc3VeTk)
- [Introducing Isograph](https://isograph.substack.com/p/introducing-isograph)

## Licensing

Isograph is an open source software project and licensed under the terms of the MIT license.

## Contributors

Thanks to all the contributors to Isograph!

<a href="https://github.com/isographlabs/isograph/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=isographlabs/isograph" />
</a>
