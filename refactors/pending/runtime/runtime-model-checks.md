# Checks for the runtime model

Every version of [runtime-model.md](runtime-model.md) is checked against this file before the owner gets it. The first section has only what the owner said, in the owner's words. Nothing is added to it that the owner did not say. The scenario lists come from the owner and from subagents, and each list says which.

## What the owner said

### The goal

- "goal is to have a good shared understanding of the isograph mental model here, not to have a concrete impl. It should work without weird exceptions for all 3 cases of store; graphql and rest; etc"
- "goal is unchanged, it's to settle on a mental model that is the simplest but no simper"
- "i feel like there is a massive simplification waiting to happen here"
- "think holistically and dont be tied to any decisions previously made or how the code or upstream works"
- "i am also not committed to any specific syntax; we can figure that out later; clear mental model is only important deliverable"
- "That's too concretely specific. We shouldn't be thinking on that level."
- "i dont think this doc sohuld talk about aliases, that is mixing levels of abstraction and not relevant"
- "one member as id is weirdly detailed"
- "it's fine fwiw to have a logical maybe fetched whose implementation is actually a missing field i dont care about impl"

### What the first message said is being conflated

- "what is part of self? is it just the id? the whole struct?"
- "what is the meaning of a field on a struct? is it 'always present on self'? is it 'an auto generated field'? etc does this work for graphql, where every field need not be fetched? (maybe graphql fields are just MaybeFetched<T> universally)"
- "what is the storage for fields"
- "the record store (i.e. not recreating a field when it already has been constructed)"
- "the field store (i.e. data is a cell (aka stream), do we support changes to self/other fields and thus re-render)"
- "does it make sense to think about no store + only record store + field store (aka normalized store)"
- "overall architecture vs implementation decisions"

### Records

- "a record is a tuple id + always present members we have never deviated from that"
- "members of structs are always present"
- "i think we need to start supporting members that contain params, but we can ignore that"
- "we re probably just missing normalization. no field contains anything else"
- "wtf does it mean for a struct to have other structs in it that doesn't make fucking sense. term can refer to president and president can refer to ters. terms cannot both be materialized"
- "rest conceivably could return a term + president denormalized tho. a president culd have array<termId>. user could transform that. term gets a president id"
- "so perhaps the id is just (entity name, id) or just id if entity name is implied by location (e.g. terms)"
- "The ID, identity, or something without an ID is presumably a path from the parent, which does have an ID, to the child. This is the relay and upstream way."
- "@id defines the unchanging aspects; this is weird! we probably need a syntax that more clearly distinguishes ... id-ness from unchanging-ness - but i think that unchanging is not worth encoding"

### MaybeFetched

- "'always present' could be MaybeFetched<T> tho?"
- "Root.term(27) can be fetched from multiple places; we can read without fetching etc; MaybeFetched is the correct modeling there"
- "iff we require that name is fetched every time, or not fetched iff we know the name already, then we may avoid it but otehrwise seems correct interms of modeling"

### Stores

- "in no store version, the president is immediately ready to be the backing record"
- "in get or create store, likewise no problem"
- "in normalized store, the parts which are mutable are wrapped in cells"
- "obviously i dont want to change the types based on what store we use; that's a runtime decision! so one thing should work for all three (which is presumably the cells thing)"

### Cells and fields

- "this is certain: each field should be thought of as a stream of results. components 'swallow' the stream, i.e. they're stable but move the re-rendering to react-land. something else like president.name is a stream<string> (here i am using stream but you should say cell)"
- "it shoud be the case that from a selection sets perspective, a mutable source (in pico parlance) is indistinguishable from a derived field, i.e. all we care about is the return type T or Cell<T>. perhaps an unchanging source can be directly T idk"
- "if we have members (that are stored as cells?) and exposed as fields, then combining cells into a single one for a selection set makes sense"
- "Ideally, we get a stream of the combined selection set."
- "It is also important to understand, or have a clear understanding of, how individual fields (which may be fields with a to, a linked field, or opaque fields) work in a selection set, and how that gets transformed into a stream of all the values or whatever. Maybe it doesn't. Maybe each individual thing is a stream."
- On a function that returns something that never updates: "yes, you should be able to do that, but it's a silly foot gun ... Probably there's nothing stopping you because it's just JavaScript from returning something that never updates."
- "i think that unchanging is not worth encoding, i.e. its simply a cell that never updates"
- "fundamentally, something that is unchanging and always present can be stored as its raw value; something changing can be stored as a cell (?) or we can have some other way to produce a cell from it. Such as whenever the object is written we update any derived cells."
- "having not digested your response fully i realize i missed another variant, which is id is unchanging + mutable members are stored in one cell, which is definitely an impl detail but is consistent"
- "each member is immutable, yeah? so interior mutability hides in cells?" This is a question.
- "does the framework understand Cell? (does it understand Array? i think most of the other types it does not... maybe?)" This is a question.
- "Array<Cell<T>> and Option<Cell<T>> implies we need to know how to traverse into these"
- "idk if we need the cells! what are the cells for that can't be handled by fields and pico sources/derived nodes?" This is a question and not a requirement.

### Process

- "before you propose a fucking model to me, please use subagents to test it"
- "if at any time you see me correcting you in ways that are predictble then you should extract the principle and make sure that each future version of your model is tested against that"
- "this isn't an oopsie, you should fix the model and reprint"
- "you should not add requirements"
- "i think i was clear as to what i wanted and some other shit you talked yourself into designing is not necessarily that"

## Principles extracted from the owner's corrections

Each line names the correction that it comes from. A line without one does not belong here.

- Every word and every type in an example is defined by a statement of the model. From "wtf is the president field on Term?" and "likewise friends? wtf?".
- Each example is written for REST and for GraphQL. From "examples of structs and fields in both RESt/GraphQL" and "poelase write out the equivalent structs etc on the graphql side".
- For each container that the model names, the model says whether the framework goes through it. From "does the framework understand Cell? (does it understand Array?)" and the line on `Array<Cell<T>>` above.
- Two forms that hold the same information get one statement. From "i really would like there to be some synthesis of these two in a way that is clearly simpler".
- A choice of implementation is not presented as a property of the model. From "your inability to separate incidental from fundamental complexity".
- A candidate has no requirement and no design that the owner did not state. Where the owner's description gives no answer for a case, the case goes to the owner as a question. From "you should not add requirements" and the line after it.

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
