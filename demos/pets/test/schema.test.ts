import { graphql } from 'graphql';
import { expect, test } from 'vitest';
import { createPetsSchema } from '../server/schema.ts';

test('a pet links to its owners, and an owner links back to the pet', async () => {
  const result = await graphql({
    schema: createPetsSchema(),
    source: `{ pet(id: "pet-4") { owners { name pets { name } } } }`,
  });
  expect(result).toEqual({
    data: {
      pet: {
        owners: [
          {
            name: 'Felix',
            pets: [
              { name: 'Makayla' },
              { name: 'Henry' },
              { name: 'Tiberius' },
            ],
          },
          {
            name: 'Ines',
            pets: [{ name: 'Tiberius' }, { name: 'Kiki' }, { name: 'Rezor' }],
          },
        ],
      },
    },
  });
});

test('the second page of the pets starts after the end cursor of the first', async () => {
  const schema = createPetsSchema();
  const fetchPage = async (after: string | null) => {
    const { data } = await graphql({
      schema,
      source: `query ($after: String) {
        pets(first: 2, after: $after, filter: { species: [DOG] }) {
          edges { node { name } }
          pageInfo { hasNextPage hasPreviousPage endCursor }
          totalCount
        }
      }`,
      variableValues: { after },
    });
    return data?.['pets'];
  };

  expect(await fetchPage(null)).toEqual({
    edges: [{ node: { name: 'Biscuit' } }, { node: { name: 'Henry' } }],
    pageInfo: { hasNextPage: true, hasPreviousPage: false, endCursor: 'pet-3' },
    totalCount: 4,
  });
  expect(await fetchPage('pet-3')).toEqual({
    edges: [{ node: { name: 'Makayla' } }, { node: { name: 'Rezor' } }],
    pageInfo: { hasNextPage: false, hasPreviousPage: true, endCursor: 'pet-6' },
    totalCount: 4,
  });
});

test('the newsfeed contains each type of its union', async () => {
  const result = await graphql({
    schema: createPetsSchema(),
    source: `{
      newsfeed {
        edges {
          node {
            __typename
            ... on CheckIn { location }
            ... on BlogPost { title }
            ... on Advertisement { advertiser }
          }
        }
      }
    }`,
  });
  expect(result).toEqual({
    data: {
      newsfeed: {
        edges: [
          { node: { __typename: 'CheckIn', location: 'Dreamland' } },
          { node: { __typename: 'CheckIn', location: 'Couch' } },
          { node: { __typename: 'CheckIn', location: 'The sunshine' } },
          {
            node: {
              __typename: 'BlogPost',
              title: 'Biscuit goes to the dog park',
            },
          },
          {
            node: {
              __typename: 'Advertisement',
              advertiser: 'The Imaginary Bone Shop',
            },
          },
        ],
      },
    },
  });
});

test('node finds objects of different types, and null for an unknown ID', async () => {
  const result = await graphql({
    schema: createPetsSchema(),
    source: `{
      pet: node(id: "pet-1") { __typename id }
      clinic: node(id: "clinic-1") { __typename id }
      unknown: node(id: "pet-0") { __typename id }
    }`,
  });
  expect(result).toEqual({
    data: {
      pet: { __typename: 'Pet', id: 'pet-1' },
      clinic: { __typename: 'Clinic', id: 'clinic-1' },
      unknown: null,
    },
  });
});

test('a quote that fails is null and leaves the other quotes', async () => {
  const result = await graphql({
    schema: createPetsSchema(),
    source: `{
      petsById(ids: ["pet-1", "pet-3"]) { insuranceQuote { pricePerMonth } }
    }`,
  });
  expect(result.data).toEqual({
    petsById: [
      { insuranceQuote: null },
      { insuranceQuote: { pricePerMonth: 16.5 } },
    ],
  });
  expect(result.errors).toMatchObject([
    {
      message: 'Makayla is too old for an insurance.',
      path: ['petsById', 0, 'insuranceQuote'],
    },
  ]);
});

test('a mutation changes the data of later queries', async () => {
  const schema = createPetsSchema();
  await graphql({
    schema,
    source: `mutation {
      checkIn(input: { petId: "pet-5", location: "Roof" }) { checkIn { id } }
    }`,
  });
  const result = await graphql({
    schema,
    source: `{ pet(id: "pet-5") { checkIns { location } } }`,
  });
  expect(result).toEqual({
    data: { pet: { checkIns: [{ location: 'Roof' }] } },
  });
});
