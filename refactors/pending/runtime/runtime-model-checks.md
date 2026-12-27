# Checks for the runtime model

Every version of [runtime-model.md](runtime-model.md) passes every check in this file before the owner gets it. Each check comes from a correction that the owner made. A new correction of a kind that could have been predicted adds a check here.

## The goal

- The model is the simplest one that covers every case below. A simpler model that leaves a case without an answer fails. A model with a statement that no case needs fails as well.

## Level of abstraction

- No statement is justified by the code of today, by an earlier doc or by upstream.
- No statement depends on syntax. Aliases, directives and keywords are not in the model.
- No statement says how a value is stored. One cell for a record, one cell for each member and a missing key for "not fetched" are all implementations, and the model is true for each of them.
- No statement is about one concrete case. A case is in an example and not in a statement.
- No statement has a detail that the model does not need, such as how a type declares which member is the ID.

## What the owner has fixed

- Each field can be read as a cell of its results. A component is stable while its data changes, and it renders again inside React.
- A record is an ID plus members that are always present.
- The ID means identity and nothing else. It is not "the part that cannot change", and the model has no concept of "cannot change".
- A record without an ID of its own is identified by the path from a parent that has one.
- Records and members are immutable. Every change is inside a cell.
- A reader of a field cannot tell a stored field from a computed one. It can tell only a `T` from a `Cell<T>`.
- Whether the value of a field can change does not depend on whether the field leads to records.
- Data that is partly there is expressed in the type of a member, as a logical `MaybeFetched<T>`. It is not expressed as a member that is missing.
- The `MaybeFetched` is on the member and not on the reference. A record can be fetched from several places and read without a fetch, so the type of a member does not depend on the place that a reader came from or on which fetch ran. `MaybeFetched` has one meaning: no write has given this member a value.
- A member is a plain `T` if and only if every write that refers to its record carries the member. Every other member is a `MaybeFetched<T>`.
- A function receives one cell that combines its whole selection set, and the model says how each kind of field takes part in it.

## Completeness

- Every word and every type in an example is defined by a statement of the model. For each one, the question "what is this in the terms of the model?" has one answer. The members `president` on a term and `friends` on a user failed this check.
- Two records that refer to each other can be represented. Nothing in the model requires a record and everything it refers to as one value.
- For each type that the model names, such as `Cell`, `Option`, `Array` and `MaybeFetched`, the model says whether the framework looks inside it. Wherever one of them can stand inside another, the model says who goes through it.
- Each example is written out for REST and for GraphQL, with the same kinds of declarations on both sides.
- Each statement holds under each of the three stores, without an exception for one of them.
- The store is chosen at run time. The declared types and the code of every function are the same under all three stores.
- Data is normalized. No field contains a record. A field that relates to a record holds the entity name and the ID of that record, or the ID alone where the type of the field names the entity.
- A response can be denormalized, with one record nested in another. The model says who turns it into records.
- The model has a concept only if a case needs it.
- The store never decides whether a type names a cell. A member is not a `T` under one store and a `Cell<T>` under another.
- Every operation that an example performs has a statement that says who performs it and what it needs to know.

## Simplicity

- When two forms hold the same information, the model has one statement that both forms satisfy.
- A difference that follows from a choice of implementation is not presented as a property of the model, and not as a contradiction.
- Each statement is needed by at least one case. A statement that follows from the others is removed.

## Process

- Independent subagents try to break a version before the owner gets it. They get the candidate text, these checks, and every scenario that broke an earlier version.
- When a case breaks the model, the model is fixed and printed again in full. A remark next to the old model is not a fix.
- A position changes only for a stated reason or a new fact. A new message from the owner is not by itself a reason.
- An answer says which of its claims were traced and which were not.

## Scenarios that broke an earlier version

- A term refers to its president, and the president refers to his terms.
- A member that holds a list of records, with a selection set under it.
- A selection under a list or an optional reference, where the selection set on each record is a cell.
- Two responses give one president two different names, and one page shows a shared computed field next to its own member.
- A value without an ID at two places, with equal contents.
- A GraphQL response that has only the selected fields, and a second response for the same record with other fields.
- A record that is reached by its ID alone, with a selection under it that no query asked for.

## Scenarios from the first round of subagents

A scenario passes when the statements give one definite answer and an app author would not call the answer a bug.

### REST

- R1. `GET /presidents` returns `[{id:5,name:"Monroe"}]`. `GET /presidents/5` returns `{id:5,name:"Monroe",bio:"...",terms:[27,28]}`. A `PATCH` returns `{id:5,name:"Teddy"}`. Under the get-or-create store, `bio` appears. Under the normalized store, the list refetch does not erase `bio`.
- R2. `GET /terms/5` returns `{number:5,start:1817,president:{id:5,name:"Monroe"}}`. Term 5 and president 5 are two records.
- R3. President 5 has `phones:[{n:"111"},{n:"222"}]`, and a refetch returns `[{n:"000"},{n:"111"},{n:"222"}]`. A computed field on a phone holds typed text. The model says which phone shows the text.
- R4. Normalized store. A page selects `term(26){Card}` and `termsNamed("Roosevelt"){Card}`. The list goes from `[26,32]` to `[32]`. `Card` of term 26 survives for `term(26)`. Search results go `[u1,u2]`, `[u2,u3]`, `[u1,u2]`, and u1 has a `zoom`. The model says what happens to the zoom.
- R5. `GET /terms/38` returns a 404 or a network error. The reader shows the error and can retry.
- R6. A rename is called three times with `"Teddy"`, `"Theodore"`, `"Teddy"`. Each call sends a `POST`, and each response is written.
- R7. Page 2 is `GET /terms?first=2&after=c2`, and `c2` arrives with page 1. Search text is typed later. One click starts two fetches. The model says where the list of pages is held.
- R8. `DELETE /terms/26` returns 204 while `President(roosevelt).terms=[26]` and `termsNamed=[26,32]`.
- R9. `name { asString { uppercase } }`, `field<T> T.luckyNumber`, `Unit.EmptyState`, `Option<User>.Profile`, an opaque `entity Clock`. The function of a field on a type without members gets the value.
- R10. Store without sharing. `GET /terms/26` returns `{number:26,president:"roosevelt"}` with the president in a separate list `included` of the same response. A second response for the same field.
- R11. `Post.author` is the bare ID `7` in a response, and a reader selects `author { name }`.

### GraphQL

- G1. Q1 `{ user(id:"u1") { id name } }`, then Q2 `{ user(id:"u1") { id email } }`, under the get-or-create store. `@defer`, `@stream` and a subscription deliver several payloads over time.
- G2. Component A selects `Query.me { name }` and B selects `Query.me { email }`. Both selections are requested.
- G3. `search` returns `[{__typename:"User",id:"1",name:"Ann"},{__typename:"Page",id:"1",title:"Home"}]`. `u1.media` changes from a `Photo` to a `Video`, neither with an ID. A selection `... on User { name } ... on Page { title }`.
- G4. `{ small: avatar(size:32) big: avatar(size:128) }` returns `{"small":"s.png","big":"b.png"}`. A member with arguments. The root record.
- G5. `{"data":{"user":{"id":"u1","email":null}},"errors":[{"path":["user","email"]}]}`. An HTTP 500.
- G6. `createComment` returns `c9`, and `p1.comments` becomes `[c1,c9]`. An optimistic `name:"Zed"` is withdrawn after a failure.
- G7. `bestFriend { name }` in one query and `bestFriend { id name }` in another.
- G8. Store without sharing. A client-only field `User.manager` returns the ID `"u5"`.
- G9. A reader holds a reference to user 7, of which nothing is written. Then user 7 is written, and the reader gets the new data, under each store that shares records.
- G10. A function returns a reference to a user that no query fetched, with `email` selected under it.
- G11. `user 5 { address { street } }` in one query and `user 5 { address { city } }` in another, where an address has no ID. Neither reader loses its field.

### Sources, selection sets and functions

- C1. `President.zoom` holds `1`. `ZoomControls` selects `zoom` and sets `1.5`. The same for `isFavorite` and for `retry`.
- C2. The function of `Root.term(3)` returns before the network answers. The response reaches the records later.
- C3. `GalleryPage(3)` selects `term(3) { president { tabTitle } }`, and `tabTitle` sets the document title and has a cleanup. Navigation to `GalleryPage(4)` restores the title, under each store, also while a sidebar still refers to the same president.
- C4. `yearsInOffice` is computed from `{start:1881,end:1881}`. A write sets `end` to 1885. No reader gets `{yearsInOffice:"1881", end:1885}`.
- C5. A function returns `["u1","u2"]`. The framework knows whether these are two references, two strings or one opaque value.
- C6. `Card` on `User` selects `friend { Card }`, and u1 and u2 are friends of each other. It terminates under each store.
- C7. `fullName` returns `first + last`, and a write changes `first`.
- C8. A subscription: one function gets responses over time. A fetch that fetches again while the first request is pending.
- C9. A component stays the same component while its data changes, and its parent does not get a new object.

### Language

- L1. `enum TermEnd { Completed, DiedInOffice(Death), Resigned(Resignation) }` with `match termEnd { DiedInOffice => { date } }`. `when Some { Card } when None { EmptyState }`. `Result<T, E>`. The variant changes from `DiedInOffice` to `Resigned`.
- L2. `GalleryPage` selects `neighbor(termNumber, Neighbor.Predecessor) { when Some { Card } }`, and `Stepper` selects the same field with `{ number }`. `left: president(x) { name }` and `right: president(y) { term }` with `x = y = 1`.
- L3. Arguments `TermNumber(1)`, `Neighbor.Predecessor`, `Range { from: 1, to: 2 }`. Two equal arguments give one run. `draft<TermNumber>(5)` and `draft<Year>(5)` are two runs.
- L4. `field User.bestFriend to User` selects `friends { id }` and returns one of them. The same for a type without an ID, such as `Edge<Term>`.
- L5. `loadFacts: fn() => { funFact birthplace }` starts both requests at the click, and each call returns a cleanup. `President.Card { load: fn() => { Card } }`.

### Identity and stores

- I1. Store without sharing. `{presidents:[{id:4,name:"Madison"},{id:5,predecessor:4}]}`, and a reader selects `predecessor { name }` on president 5.
- I2. Get-or-create store. `{id:5,predecessor:4}` is written, a page selects `predecessor { name }`, and `{id:4,name:"Madison"}` is written later.
- I3. `Root.term(5)` on two pages under the store without sharing.
- I4. `Root.search("mon")` returns `[{label:"A"},{label:"B"}]`, later `[{label:"Z"},{label:"A"},{label:"B"}]`, without IDs. No store reads `A, B, B`.
- I5. Cleveland is nested in terms 22 and 24 of one response, and in two responses. The model says how many `zoom` values exist under each store.
- I6. Page A gets `{id:5,name:"Monroe"}`, then page B gets `{id:5,name:"J. Monroe",birthYear:1758}`, under each store.

## Scenarios from the second round of subagents

- S1. Store without sharing. `Root.term(27)` writes `{number:27,start:1909}`, and a retry writes `{number:27,start:1910}`. The second payload of `@defer` is `{id:5,email:"a@x"}`. `GET /presidents/5/bio` returns `{bio:"..."}`.
- S2. `GET /parties` returns `[{id:"R",name:"Republican"}]` and `GET /presidents/5` returns `{id:5,name:"Taft",party:"R"}`, in either order.
- S3. Get-or-create store. `Query.me` is user 5, and after a login it is user 6. `email` is fetched with an error, and a retry succeeds.
- S4. `{"id":"c1","author":7}` where `author` is an `Actor`, which is a `User` or a `Bot`.
- S5. A response has `president: 5` where another has an object. An opaque `metadata: {"a":1}`. `bio: null` against an absent `bio`.
- S6. Order 9 has `items:[{line:1},{line:2}]`, and a refetch inserts `line:0` in front.
- S7. Store without sharing. A `PATCH` response changes what the page shows for president 5.
- S8. `Root.favorite` returns president 9 from an ID in local storage, and `name` is a `String`.
- S9. `{user:{id:5,bestFriend:{name:"B"}}}` in one query, and `bestFriend { id name }` in another.
- S10. `more("c2")` is called while the first page is not fetched. The page arrives after the call returned.
- S11. A reads `Root.query { me { name } }` and B reads `Root.query { me { email } }`. One `Query` record exists.
- S12. A page is loaded before React renders. The requests start at the load. A render that React discards cancels nothing. `tabTitle`, whose value nobody uses, runs.
- S13. On one page, term 22 comes from `/terms/23/predecessor` and term 24 from `/terms/23/successor`, and both refer to Cleveland. The model says how many Cleveland records exist under each store.
- S14. A page shows term 4 fully written as a neighbor. A click reads `Root.term(4)`. The model says whether a request is sent, under each store.
- S15. Page 2 fails. The retry calls the same deferred selection set with the same cursor before the failed call ends.
- S16. The function of `zoom` also selects `name`. A write changes `name`, and the zoom stays 1.5.
- S17. Two readers hold `tabTitle`, and `name` changes.
- S18. A `DELETE` succeeds while the deleted record is in a list that another function holds.
- S19. Under the stores that share, a zoom level and a navigation: the model says when the zoom survives.
