# Proposed GraphQL mutation API

The [Pets profile](../../../demos/pets/src/PetPage.tsx) shows a tagline editor next to the pet card. The profile selects `id` and `tagline` and passes them to the editor. The editor uses [the page’s globals](../../../demos/pets/src/PetsApp.tsx#L10-L28).

```tsx
const saveTagline = iso(`
  fn(petId: String, tagline: String) => Cell* Result* Async* mutation {
    setTagline(SetTaglineInput { petId: petId, tagline: tagline }) {
      pet { id tagline }
    }
  }
`);

function TaglineEditor({ id: petId, tagline }: PetTagline) {
  async function onSave(tagline: string): Promise<void> {
    await submit(saveTagline, {
      ...globals,
      optimisticResponse: { pet: { id: petId, tagline } },
    }, petId, tagline);
  }
  return <TaglineForm tagline={tagline} onSave={onSave} />;
}
```

## What TypeScript checks

The top-level `fn` selects one field on the schema’s mutation root through `Root.mutation`. The [input struct](../../past/graphql-plugin/pr-graphql-input-objects.md) takes the two strings. TypeScript infers the arguments, optional prediction and result from the operation alone.

```ts
type PetTagline = { readonly id: Pet['id']; readonly tagline: string };
type SavedTagline = { readonly setTagline: { readonly pet: PetTagline } };
type SaveOptions = {
  readonly graphqlStore: GraphQLStore;
  readonly graphqlFetch: GraphQLFetch;
  readonly optimisticResponse?: { readonly pet: PetPrediction };
};

declare function submit(
  operation: typeof saveTagline,
  options: SaveOptions,
  petId: string,
  tagline: string,
): Promise<SavedTagline>;
```

The [payload](../../../demos/pets/schema.graphql#L326-L333) has no ID and belongs to one submission. Its `pet` points to the shared pet record. `PetPrediction` requires the pet’s ID and accepts optional scalar fields such as `tagline`. The app can predict selected fields that take no arguments. Omitting a field leaves its value alone.

## What happens on save

Each call to `submit` sends one mutation, even when two calls have identical inputs. Opening the profile, rendering it again or retrying a query sends no mutation.

The [optimistic layer](../../../libs/isograph-store/src/optimisticStoreLayer.ts#L110-L123) shows the predicted tagline immediately in every mounted view of the pet. The client sends conflicting saves in order. The [confirmed response](../../../libs/isograph-store/src/optimisticStoreLayer.ts#L209-L240) replaces only its own prediction. The helper reads that layer before replaying later edits. If the server confirms “A” while the next edit predicts “B”, the first caller receives “A” and the profile keeps showing “B”.

- A complete response resolves the promise with `SavedTagline` and the form closes. A typed business result belongs to the returned data.
- A failure before dispatch or proof that the server refused execution rejects the promise with `kind: 'MutationError.Rejected'` and the cause.
- A lost reply, execution error, partial response with errors, missing requested key or invalid null rejects it with `kind: 'MutationError.Unconfirmed'` and the cause.

Both failures remove only that prediction and keep the draft. After an unconfirmed save, the form checks the server before offering to resend. If the user leaves the page, the save still finishes in the submitting account’s store.

A [read](./graphql-read-consistency.md) started before confirmation can still supply unrelated fields. It cannot undo the save, even when the confirmed value equals the previous one. The tagline needs no refetch. For changes to list membership, the caller identifies affected lists and the plugin refreshes their active queries. A refresh failure leaves the save confirmed.
