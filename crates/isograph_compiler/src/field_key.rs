use common_lang_types::{CanonicalTypeArguments, EntityName};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{IsoType, ParentKey, ParentKeyKind};
use prelude::Postfix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    #[display("$any")]
    EveryType,
}

impl FieldOwner {
    pub fn of(ty: &IsoType) -> Self {
        match ty {
            IsoType::Entity(entity) => Self::Entity(entity.name()),
            IsoType::Parameter(_) => Self::EveryType,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum ParentPattern {
    #[display("")]
    General,
    #[display("{_0}")]
    Specific(CanonicalTypeArguments),
}

impl ParentPattern {
    pub fn of(parent: &ParentKey) -> Self {
        match parent.kind() {
            ParentKeyKind::EveryType | ParentKeyKind::General(_) => Self::General,
            ParentKeyKind::Specific(entity) => {
                let mut encoded = String::new();
                entity
                    .arguments()
                    .iter()
                    .for_each(|arg| encode(arg, &mut encoded));
                Self::Specific(encoded.intern().to())
            }
        }
    }
}

fn encode(parent: &ParentKey, out: &mut String) {
    out.push('$');
    match parent {
        ParentKey::Position(index) => {
            out.push('$');
            out.push_str(index.to_string().as_str());
        }
        ParentKey::Entity(entity) => {
            out.push_str(entity.name().lookup());
            entity.arguments().iter().for_each(|arg| encode(arg, out));
        }
    }
}
