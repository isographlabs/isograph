use prelude::Postfix;

pub(crate) fn fraction_or_exponent(text: &str) -> Option<()> {
    text.contains(['.', 'e', 'E']).to_option()
}
