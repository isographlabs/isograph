use std::fmt::Debug;

use crate::HostLanguage;

/// An extension of the compiler that is compiled into the binary.
pub trait Plugin<THostLanguage: HostLanguage>: Debug {
    const NAME: &'static str;
}

/// A `Plugin` of any type, so that different plugins can be in one list. Every
/// `Plugin` implements it.
pub trait AnyPlugin<THostLanguage: HostLanguage>: Debug {
    fn name(&self) -> &'static str;
}

impl<TPlugin: Plugin<THostLanguage>, THostLanguage: HostLanguage> AnyPlugin<THostLanguage>
    for TPlugin
{
    fn name(&self) -> &'static str {
        TPlugin::NAME
    }
}

pub type Plugins<THostLanguage> = &'static [&'static dyn AnyPlugin<THostLanguage>];
