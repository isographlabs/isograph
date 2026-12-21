use intern::Lookup;
use isograph_parser::NumberValue;
use prelude::Postfix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;

pub(crate) fn finite_number(number: NumberValue) -> Result<(), NotFinite> {
    let text = number.0.lookup();
    if fraction_or_exponent(text).is_none() || text.parse::<f64>().is_ok_and(f64::is_finite) {
        ().wrap_ok()
    } else {
        NotFinite.wrap_err()
    }
}

pub(crate) fn fraction_or_exponent(text: &str) -> Option<()> {
    text.contains(['.', 'e', 'E']).to_option()
}
