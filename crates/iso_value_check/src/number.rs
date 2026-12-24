use intern::Lookup;
use isograph_parser::NumberValue;
use prelude::Postfix;

pub(crate) fn finite_number(number: NumberValue) -> Result<(), String> {
    if number.0.lookup().parse::<f64>().is_ok_and(f64::is_finite) {
        ().wrap_ok()
    } else {
        "This number has no finite value as a `Number`."
            .to_owned()
            .wrap_err()
    }
}

#[cfg(test)]
mod tests {
    use super::finite_number;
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
            std::array::from_fn(|_| {
                "This number has no finite value as a `Number`."
                    .to_owned()
                    .wrap_err()
            })
        );
    }
}
