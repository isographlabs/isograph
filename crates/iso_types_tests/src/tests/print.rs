use prelude::Postfix;

use super::*;

#[test]
fn a_type_prints_in_iso_syntax() {
    let source = "Either<Array<Option<Number>>, Result<String, Cursor>>";
    assert_eq!(
        resolved(compiled(DECLARATIONS).reference(), source).to_string(),
        source
    );
}
