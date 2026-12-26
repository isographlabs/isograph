use intern::Lookup;
use intern::string_key::Intern;
use iso_types::NumberLiteralText;
use isograph_parser::NumberValue;
use prelude::Postfix;

/// The shortest text of a finite number. Two literals with the same value, such
/// as `1` and `1.0`, are the same `FiniteNumber`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct FiniteNumber(NumberLiteralText);

impl FiniteNumber {
    pub fn text(self) -> NumberLiteralText {
        self.0
    }
}

pub fn finite_number(number: NumberValue) -> Result<FiniteNumber, String> {
    let value = number
        .0
        .lookup()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| "This number has no finite value as a `Number`.".to_owned())?;
    let text = format!("{value:?}");
    let shortest = text.strip_suffix(".0").unwrap_or(text.as_str());
    FiniteNumber(shortest.intern().to()).wrap_ok()
}

#[cfg(test)]
mod tests {
    use super::finite_number;
    use intern::Lookup;
    use intern::string_key::Intern;
    use isograph_parser::NumberValue;
    use prelude::Postfix;

    #[test]
    fn a_finite_number_has_the_shortest_text_of_its_value() {
        for (literal, shortest) in [
            ("1e0", "1"),
            ("0.0", "0"),
            ("-0.0", "-0"),
            ("1000000000000000000000", "1e21"),
            ("9007199254740993", "9007199254740992"),
        ] {
            let number = finite_number(NumberValue(literal.intern().to()));
            assert_eq!(
                number.map(|number| number.text().lookup()),
                shortest.wrap_ok(),
                "{literal}"
            );
        }
    }

    #[test]
    fn overflowing_integers_decimals_and_exponents_are_rejected() {
        let integer = "9".repeat(309);
        let decimal = format!("{integer}.0");
        assert_eq!(
            [integer.as_str(), decimal.as_str(), "1e309"]
                .map(|literal| finite_number(NumberValue(literal.intern().to()))),
            std::array::from_fn(|_| {
                "This number has no finite value as a `Number`."
                    .to_owned()
                    .wrap_err()
            })
        );
    }
}
