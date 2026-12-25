use indexmap::IndexSet;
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
    let parameters = (0..arguments.len())
        .map(|i| type_parameter(format!("T{i}").as_str()))
        .collect::<IndexSet<_>>();
    let head = EntityHead::resolve(entity_name(name), || parameters.as_slice().wrap_some())
        .expect("the fixture defines this entity");
    IsoType::Entity(
        head.apply::<()>(arguments.into_iter().map(Ok).collect())
            .expect("the fixture passes the declared arguments")
            .expect("the arguments have no error"),
    )
}
pub(crate) fn parameter(name: &str) -> IsoType {
    IsoType::Parameter(type_parameter(name))
}

pub(crate) fn entity_name(name: &str) -> EntityName {
    name.intern().to()
}

pub(crate) fn type_parameter(name: &str) -> TypeParameterName {
    name.intern().to()
}
