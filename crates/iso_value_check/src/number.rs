use intern::Lookup;
use isograph_parser::NumberValue;
use prelude::Postfix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;

pub(crate) fn finite_number(number: NumberValue) -> Result<(), NotFinite> {
    if number.0.lookup().parse::<f64>().is_ok_and(f64::is_finite) {
        ().wrap_ok()
    } else {
        NotFinite.wrap_err()
    }
}

#[cfg(test)]
mod tests {
    use super::{NotFinite, finite_number};
    use intern::string_key::Intern;
    use isograph_parser::NumberValue;
    use prelude::Postfix;

    #[test]
    fn overflowing_integers_decimals_and_exponents_are_rejected() {
        let integer = "9".repeat(309);
        let decimal = format!("{integer}.0");
        assert_eq!(
            [integer.as_str(), decimal.as_str(), "1e309"]
                .map(|literal| finite_number(NumberValue(literal.intern().to()))),
            [NotFinite.wrap_err(); 3]
        );
    }
}
