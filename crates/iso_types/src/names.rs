use string_key_newtype::string_key_newtype;

// The name of an entity: `User` in `field User.name`.
string_key_newtype!(EntityName);

string_key_newtype!(DescriptionValue);

// The name of a selectable: `name` in `field User.name`.
string_key_newtype!(SelectableName);

// A key of an object value: `id` in `{ id: 4 }`.
string_key_newtype!(ValueKeyName);

// The name of a variable: `number` in
// `field Root.president(number: Int)` and in `president(number)`.
string_key_newtype!(VariableName);

// A type parameter of a declaration or of a field, `T` in
// `entity Pair<T, E>` and in `field<T> Page<T>.count`.
string_key_newtype!(TypeParameterName);

// The name of a variant of an enum, `Compact` in
// `enum Size { Compact, Full }`. Scoped to its enum.
string_key_newtype!(VariantName);

// The contents of a string literal: `hi` in `"hi"`.
string_key_newtype!(StringLiteralValue);

// The text of a number as written, with its sign: `42`, `-7`.
string_key_newtype!(NumberLiteralText);
