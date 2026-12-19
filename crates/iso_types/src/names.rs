use string_key_newtype::string_key_newtype;

// The name of an entity or of a built-in type, which share one namespace:
// `Cursor` in `struct Cursor(String)`, and `String`.
string_key_newtype!(EntityName);

// A key of a record struct or of a record value: `from` in
// `struct Range { from: Number }` and in `Range { from: 1 }`.
string_key_newtype!(RecordKey);

// The name of a variable: `number` in
// `field Root.president(number: Number)` and in `president(number)`.
string_key_newtype!(VariableName);

// A type parameter of a declaration or of a field, `T` in
// `entity Pair<T, E>` and in `field<T> Page<T>.count`.
string_key_newtype!(TypeParameterName);

// The name of a variant of an enum, `Compact` in
// `enum Size { Compact, Full }`. Scoped to its enum.
string_key_newtype!(VariantName);

// The name of a field, `contains` in `field<T> Page<T>.contains(item: T)`.
string_key_newtype!(FieldName);

// The characters between the quotes of a string, as written, with each
// escape sequence: `say \"hi\"` in `"say \"hi\""`.
string_key_newtype!(StringLiteral);

// The text of a number as written, with its sign: `-0`, `1.5`, `1e10`.
string_key_newtype!(NumberLiteralText);
