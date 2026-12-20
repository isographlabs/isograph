use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityHead, EntityName, IsoType, TypeParameterName};

pub(crate) fn string() -> IsoType {
    entity("String", Vec::new())
}
pub(crate) fn number() -> IsoType {
    entity("Number", Vec::new())
}
pub(crate) fn array(item: IsoType) -> IsoType {
    entity("Array", item.wrap_vec())
}
pub(crate) fn entity(name: &str, arguments: Vec<IsoType>) -> IsoType {
    let head = EntityHead {
        name: entity_name(name),
        arity: arguments.len(),
    };
    IsoType::apply(head, arguments).expect("the head takes exactly the supplied arguments")
}
pub(crate) fn parameter(name: &str) -> IsoType {
    IsoType::parameter(type_parameter(name))
}

pub(crate) fn entity_name(name: &str) -> EntityName {
    name.intern().to()
}

pub(crate) fn type_parameter(name: &str) -> TypeParameterName {
    name.intern().to()
}
