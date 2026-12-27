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
- A function receives one cell that combines its whole selection set, and the model says how each kind of field takes part in it.

## Completeness

- Every word and every type in an example is defined by a statement of the model. For each one, the question "what is this in the terms of the model?" has one answer. The members `president` on a term and `friends` on a user failed this check.
- Two records that refer to each other can be represented. Nothing in the model requires a record and everything it refers to as one value.
- For each type that the model names, such as `Cell`, `Option`, `Array` and `MaybeFetched`, the model says whether the framework looks inside it. Wherever one of them can stand inside another, the model says who goes through it.
- Each example is written out for REST and for GraphQL, with the same kinds of declarations on both sides.
- Each statement holds under each of the three stores, without an exception for one of them.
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
