use intern::Lookup;
use isograph_parser::IntegerValue;
use prelude::Postfix;

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "PR 24 checks integer arguments")
)]
pub(crate) fn exact_number(integer: IntegerValue) -> Result<(), InexactInteger> {
    let text = integer.0.lookup();
    let number = text
        .parse::<f64>()
        .expect("the lexer reads a number as text that f64::from_str accepts");
    if format!("{number:.0}") == text {
        ().wrap_ok()
    } else {
        InexactInteger.wrap_err()
    }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "PR 24 reports inexact integer arguments")
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This integer has no exact value as a `Number`.")]
pub struct InexactInteger;

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use isograph_parser::IntegerValue;
    use prelude::Postfix;

    use super::{InexactInteger, exact_number};

    fn integer(text: &str) -> IntegerValue {
        IntegerValue(text.intern().to())
    }

    #[test]
    fn consecutive_integers_above_two_to_the_53_can_differ_in_exactness() {
        assert_eq!(exact_number(integer("9007199254740992")), ().wrap_ok());
        assert_eq!(
            exact_number(integer("9007199254740993")),
            InexactInteger.wrap_err()
        );
        assert_eq!(exact_number(integer("9007199254740994")), ().wrap_ok());
    }

    #[test]
    fn negative_zero_is_exact() {
        assert_eq!(exact_number(integer("-0")), ().wrap_ok());
    }

    #[test]
    fn an_integer_beyond_the_largest_finite_number_is_inexact() {
        let text = format!("1{}", "0".repeat(309));
        assert_eq!(
            exact_number(integer(text.as_str())),
            InexactInteger.wrap_err()
        );
    }
}
