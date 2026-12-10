import { iso } from './__isograph/iso';

export const Owner = iso(`entity Owner`);

export const displayName = iso(`
  field Owner.displayName "How the owner signs their name."
`)(function displayName() {
  return 'The owner';
});

export const OwnerBadge = iso(`
  field Owner.OwnerBadge {
    displayName
  }
`)(function OwnerBadge({ data }) {
  return `Owned by ${data.displayName}`;
});

export const owner = iso(`
  field Pet.owner to Owner! {
    id
  }
`)(function owner({ data }) {
  return { entityName: 'Owner' as const, id: `owner-of-${data.id}` };
});
