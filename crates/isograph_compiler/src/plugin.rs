use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, DescriptionValue, Diagnostic,
    DiagnosticResult, EmbeddedLocation, EntityName, ExportName, FileSpan, IsoLiteralStartIndex,
    LiteralSpan, LoadableText, Location, PluginFileName, RelativePathToSourceFile, SelectableName,
    ValueKeyName, VariableName, VariantName, relative_path_from_absolute_and_working_directory,
};
use indexmap::IndexSet;
use intern::string_key::Intern;
use iso_types::{FieldType, IsoType, TypeParameterName};
use iso_value_check::{ArgumentValue, ConstructorShape};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::declaration::{check_type, check_type_parameter_name};
use crate::declaration_index::{definitions_of_entity, lowercase, names_by_key, possible_owners};
use crate::entity_definition::{
    EntityDefinitionId, declared_key, definition_of_plugin_entity, entity_body,
};
use crate::isograph_database::DiskFile;
use crate::project_config::{compiler_config, config_directory};
use crate::resolve_selection::definitions_on;
use crate::schema::loadable_literals;
use crate::selectable_definition::{
    HeaderPart, ParameterPart, SelectableDefinitionId, definition_of_plugin_field,
    type_parameters_in,
};
use crate::{
    ClientId, CompilationProfile, Directive, EnumDirectiveSet, FieldOwner, HostLanguage,
    IsographDb, LoadablePlanKey, LocalOrGlobal, ParameterSource, PlanIndex,
    SelectableDeclarationDirectiveSet, StepIndex, entity_names, loadable_has_errors, plans_of_fns,
};

/// A plugin gives a project types and fields that no `iso` literal declares.
/// The plugin `graphql`, for example, reads a GraphQL schema and defines the
/// type `Pet` and the field `Pet.name`. A plugin can also add its own steps to
/// what a `fn` runs, such as a step that sends a request, and it can report
/// errors in the files that it reads.
///
/// A plugin is usually an empty struct. It is a part of the compiler, because
/// `main` passes it to `isograph_cli::run`, and a project turns it on with a
/// key in its config. Only `NAME` and `Config` are required. The default of
/// each function adds nothing.
///
/// No function has a `self`. The compiler calls `files` first and the others in
/// any order, and a call cannot leave a value for the next one.
///
/// # Arguments
///
/// - `db` is the database of the compiler, which has the files and the literals
///   of the project. You pass it to functions such as `file_contents`.
/// - `client` says which text a file has: the one on disk, or the one in an
///   editor, which may not be saved yet. You pass it on together with `db`.
/// - `config` is the value that the project gave the plugin in its config.
///
/// # What a function can read
///
/// The compiler can call each function again after any edit. Work that takes
/// long, such as parsing a schema, belongs in a function with `#[memo]`, which
/// stores its result.
///
/// The compiler stores what it computes from the answers. It does not notice
/// that an answer changes if the reason is not in `db`. So a function reads a
/// file with `file_contents` and never with `std::fs`, and it does not read a
/// clock or an environment variable.
///
/// The compiler panics if a function asks for something that depends on its own
/// answer, directly or through another function that it calls.
///
/// - `entity` and `Self::entity_names` can read files. They must not ask for a
///   type or a field.
/// - `field` and `field_names` can read files and call the functions
///   `entity_names`, `entity_body` and `named_type_parameters` of this crate.
///   They must not ask for a field.
/// - The other functions can ask for types and fields. `errors` and `additions`
///   must not ask for the errors of the project, as `compiler_errors_in_file`
///   and `IsographDb::editor_buffer_paths_of_client` do.
///
/// # Errors
///
/// Return an error for every mistake that the author of the app can make,
/// because a panic ends the compiler.
///
/// The compiler reports an error of `entity_names` or `field_names`, and an
/// error of `entity` or `field` for a name in these lists, even if no literal
/// uses the name. The error appears once, at its location, which is a range in
/// the text that `file_contents` returns. An error without a location appears
/// at the plugin in the config. A literal that uses the name then gets no error
/// of its own.
///
/// If the name is not in the list, each literal that uses it shows the message
/// in place of "is not defined", and the location is not used. This is how a
/// plugin explains why it does not support something.
///
/// An error of `additions` also appears once, at its location or at the plugin
/// in the config.
#[expect(unused_variables, reason = "a default returns nothing")]
pub trait Plugin<THostLanguage: HostLanguage>: Debug + Sync {
    /// The name under which a project turns the plugin on. With the name
    /// `"flags"`, the config has the key `flags` in its section `plugins`, and
    /// the generated files of the plugin are in `__isograph/plugins/flags`. A
    /// plugin without a key in the config is off. Two plugins of one compiler
    /// need different names.
    const NAME: &'static str;

    /// The options that a project can set. `serde` reads this type from the
    /// value in the config, such as `{ "file": "flags.json" }`.
    ///
    /// A key that the type does not have is an error in the config, also
    /// without `#[serde(deny_unknown_fields)]`. The compiler cannot find such a
    /// key in a type with `#[serde(flatten)]`, in an untagged enum or in an
    /// internally tagged enum.
    type Config: DeserializeOwned;

    /// The files that the plugin reads, such as a schema. The compiler reads
    /// and watches them, and the other functions get their text from
    /// `file_contents`. A relative path starts at the folder of the config.
    ///
    /// The compiler calls this function first, each time that it reads the
    /// config. If it returns an error, the error appears at the plugin in the
    /// config, even if it has a location, and no other function is called. If a
    /// file does not exist, the compiler reports that itself, and
    /// `file_contents` returns `None`.
    fn files(config: &Self::Config) -> DiagnosticResult<Vec<PathBuf>> {
        Vec::new().wrap_ok()
    }

    /// Defines the type `name`, such as `Pet`, and returns the generated files
    /// that the type needs.
    ///
    /// The compiler calls this function when it needs to know what a type name
    /// is. It asks every plugin about every name, even about `String` and the
    /// types of the project, so return `Ok(None)` for a name that is not yours.
    /// A name for which this function returns a type also has to be in
    /// `entity_names`.
    fn entity<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, THostLanguage>>> {
        None.wrap_ok()
    }

    /// Lists every type that `entity` defines. The compiler uses the list for
    /// completion, to write `types.ts` and the files of the types, and to find
    /// types with conflicts or errors.
    ///
    /// The compiler does not compare the list with `entity`. A literal can use
    /// a type that is missing here, but the type is not in `types.ts`. If the
    /// list has a name for which `entity` returns `Ok(None)`,
    /// `isograph compile` fails.
    ///
    /// The list can also have a name for which `entity` returns an error. The
    /// compiler then reports the error even if no literal uses the name.
    fn entity_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
    ) -> DiagnosticResult<Vec<EntityName>> {
        Vec::new().wrap_ok()
    }

    /// Defines the field `name` on the type `owner`, and returns the generated
    /// files that the field needs. For `Pet.name`, `owner` is
    /// `FieldOwner::Entity` with `Pet`, and `name` is `name`. The files are
    /// written if a literal selects the field.
    ///
    /// The compiler calls this function when it needs to know what a field is.
    /// To find `name` on a `Pet`, it asks about `Pet` and also about
    /// `FieldOwner::EveryType`, which is for fields that every type has, such
    /// as `field<T> T.log`. Return `Ok(None)` for a field that is not yours.
    /// The owner can be a type of the project or of another plugin. If it is a
    /// struct of this plugin, do not return its members here, because `entity`
    /// has already defined them.
    ///
    /// The compiler can ask about one name on every type. So find out first
    /// whether the field is yours, and do everything that takes long after
    /// that.
    ///
    /// `Field::parent` has to fit `owner`. It is a type of that entity, such as
    /// `Option<Pet>` for `Option`, or a type parameter for `EveryType`.
    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, THostLanguage>>> {
        None.wrap_ok()
    }

    /// Lists every field that `field` defines on `owner`. The compiler uses the
    /// list for completion, and to find fields with conflicts or errors.
    ///
    /// The compiler does not compare the list with `field`, so a literal can
    /// select a field that is missing here. It calls this function for
    /// `EveryType` and for each type that a literal defines or that a plugin
    /// has in `entity_names`. It does not ask about other types, so nothing
    /// reports a field on a type that does not exist. As in `entity_names`, the
    /// list can have a name for which `field` returns an error.
    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        Vec::new().wrap_ok()
    }

    /// Says where a type is defined, so that "Go to Definition" on `Pet` can
    /// open the line `type Pet` in the schema. Return `None` if there is no
    /// such place.
    ///
    /// The location is the range of the name in the text that `file_contents`
    /// returns, usually for one of `files`. The compiler calls this function
    /// only for a type that `entity` defines.
    ///
    /// The location is not a part of `Entity`, because every edit above the
    /// definition moves it. The compiler would then check everything that uses
    /// the type again.
    fn entity_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        None
    }

    /// Says where a field is defined, as `entity_location` does for a type. The
    /// compiler calls this function for the fields that `field` defines, and
    /// for the members of the structs that `entity` defines.
    fn field_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        None
    }

    /// Reports the errors in one of `files` that belong to no type or field,
    /// such as a syntax error between two definitions of a schema.
    ///
    /// The compiler calls this function for each file when it collects the
    /// errors of the project. A literal is still checked if this function
    /// returns an error, but no generated files are written.
    ///
    /// Each span is a range of bytes in the text that `file_contents` returns
    /// for `path`. If `file_contents` returns `None`, return no errors, because
    /// a span has to be in a text.
    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        Vec::new()
    }

    /// Adds steps to what a `fn` runs, and returns the generated files that the
    /// steps need. The plugin `graphql` adds a step that sends the request of a
    /// page before the fields of the page are constructed.
    ///
    /// A `fn` runs a plan, which is a list of steps, and most steps construct
    /// one field. If a field leads to records, such as `Root.pet to Pet`, these
    /// records have a plan of their own. `reached_plans` returns the plan
    /// `root` and all plans below it, and `ReachedPlan::steps` returns the
    /// steps of one of them. Neither returns a step that a plugin added.
    ///
    /// The compiler calls this function to check the project, also in an open
    /// editor, to write the generated files, and to show an entrypoint on
    /// hover. It calls the function once for each different plan of a `fn`.
    /// `root` is the plan of an entrypoint, such as `fn() => HomePage`, or of a
    /// nested `fn` in a selection set, such as `loadMore: fn() => { age }`. Two
    /// of them with equal plans share one call. The plan of a nested `fn` is
    /// not below the plan of the `fn` around it.
    ///
    /// The files are written even if the list of steps is empty.
    ///
    /// Return an error if the plugin does not support what a `fn` selects. The
    /// location can be in a literal of the app. The compiler does not check an
    /// entrypoint that reaches an error in a literal, so the error of the
    /// plugin appears when the other one is fixed.
    fn additions<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, THostLanguage>> {
        WithFiles {
            value: Vec::new(),
            files: Vec::new(),
        }
        .wrap_ok()
    }
}

/// Puts a new step at one place in a plan. `Plugin::additions` returns a list
/// of them.
///
/// A new step does not change what the rest of the app receives. The other
/// steps get the same values as without it, and the `fn` returns the same
/// value.
///
/// If several steps have the same `plan` and `index`, those of the first plugin
/// in the list of `isograph_cli::run` run first. The steps of one plugin run in
/// the order in which `Plugin::additions` returns them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    /// The plan that gets the step, as a position in the list that
    /// `reached_plans` returns for `root`. `PlanIndex(0)` is the plan of the
    /// `fn` itself. The compiler ignores a step for a plan that is not in the
    /// list.
    pub plan: PlanIndex,
    /// The new step runs before the step at this position, so `StepIndex(0)` is
    /// the start of the plan. If there is no step at this position, the new
    /// step runs last. The positions do not count added steps.
    pub index: StepIndex,
    /// What runs at this place.
    pub step: PluginStep,
}

/// A step that calls a function in a generated file of the plugin. The step
/// runs for each record that its plan runs on.
///
/// The function receives one object. Its `self` is the record, even if the type
/// of the record has an `@id`, and its `parameters` has the values of
/// `arguments` and `globals`. Neither the compiler nor TypeScript checks that
/// the function fits these values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginStep {
    /// The function to call. Return its file from `Plugin::additions` too.
    pub function: PluginExport,
    /// `Disposable` means that the function returns a pair of a value and a
    /// cleanup, like the function of a field with `@disposable`. With `None`,
    /// the compiler ignores what the function returns.
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The values that the function finds in `parameters`, by name. A value can
    /// be written here, or it can be copied from an argument of another step in
    /// a plan of the same `fn`, such as the ID in `pet(id)`.
    ///
    /// If a value contains a global, add this global to `globals`. You can
    /// leave it out only if a field in the same `fn` already needs it.
    pub arguments: BTreeMap<VariableName, ArgumentValue<LocalOrGlobal>>,
    /// Values that the app has to pass, by name and with their types, such as a
    /// function that sends requests. The app passes them in the first argument
    /// of each entrypoint that runs the step, and of each entrypoint with a
    /// nested `fn` that runs it. The function finds them in `parameters`.
    ///
    /// Within one `fn`, a global has the same type everywhere. Otherwise
    /// `isograph compile` fails. The compiler does not check that the type
    /// exists.
    pub globals: BTreeMap<VariableName, IsoType>,
}

/// A type that a plugin defines. Isograph calls every type an entity.
///
/// If a type in it does not exist or has the wrong number of arguments, the
/// error appears at the plugin in the config.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    /// The text that the editor shows when somebody hovers over the type. It is
    /// Markdown, like the text of `@description` in a literal.
    pub description: Option<DescriptionValue>,
    /// The type parameters after the name, such as `T` in
    /// `struct Edge<T> { node: T }`. A type in `body` refers to one of them
    /// with `IsoType::Parameter`.
    pub type_parameters: Vec<TypeParameterName>,
    /// What a value of the type is.
    pub body: EntityBody,
}

/// What a value of a type is. A literal can declare the same four kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntityBody {
    /// A type that the plugin writes in TypeScript, such as
    /// `export type Voice = (text: string) => string`. The export has the type,
    /// and it needs as many type parameters as the entity. This is like an
    /// `entity` literal.
    Opaque(PluginExport),
    /// A value of another type under a name of its own, such as
    /// `struct PetId(String)`. The item is the type in the parentheses. The
    /// compiler writes the TypeScript type.
    Wrapper(IsoType),
    /// A record with members, such as `struct Pet { name: String }`. The
    /// compiler writes its TypeScript type.
    Struct(Struct),
    /// One of several variants, such as `enum Mood { Happy, Hungry(Food) }`.
    /// The compiler writes the TypeScript type.
    Enum(Enum),
}

/// The members of a struct. A selection can read each of them, so a plugin does
/// not define a field for a member.
///
/// Whoever creates a record has to provide all members. For a value that can
/// arrive later, define a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
    /// The member that identifies a record, such as `id: PetId @id`. The
    /// function of each field on the type receives its value as `self`. Without
    /// such a member, the function receives the whole record.
    pub id: Option<(ValueKeyName, Member)>,
    /// The other members.
    pub members: BTreeMap<ValueKeyName, Member>,
}

/// One member of a struct, such as `name: String`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The type after the colon.
    pub type_: IsoType,
    /// The text that the editor shows when somebody hovers over the member. It
    /// is Markdown, and also the comment of the member in the TypeScript type.
    pub description: Option<DescriptionValue>,
}

/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enum {
    /// `Unwrappable` is `@unwrappable` in an `enum` literal, such as
    /// `enum Access<T> @unwrappable { Denied(String), Granted(T) }`. An author
    /// can then write `Access* { chart }` for a field `chart` of the type
    /// `Access<String>`. In the object of this selection set, `chart` is a
    /// `String`, and `data` is an `Access<{ … }>` around the object. If `chart`
    /// is a `Denied`, this `Denied` is the value of `data`.
    ///
    /// Such an enum has one type parameter and two variants. The payload of one
    /// variant is the type parameter, and the payload of the other one does not
    /// contain it.
    pub directive_set: EnumDirectiveSet,
    /// The variants by name.
    pub variants: BTreeMap<VariantName, Variant>,
}

/// One variant of an enum, such as `Happy` or `Hungry(Food)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    /// The type in the parentheses, or `None` for a variant without them.
    pub payload: Option<IsoType>,
    /// The text that the editor shows when somebody hovers over the variant. It
    /// is Markdown.
    pub description: Option<DescriptionValue>,
}

/// Something that a plugin defines, together with the generated files that it
/// needs.
#[derive(PartialEq)]
pub struct WithFiles<T, THostLanguage: HostLanguage> {
    /// The type, the field or the list of steps.
    pub value: T,
    /// The files that `value` points to, and each file of the plugin that these
    /// files import. A file of a type in `entity_names` can be missing, because
    /// it is always written. The compiler does not notice another missing file.
    /// TypeScript then reports that it cannot find the module.
    pub files: Vec<PluginFile<THostLanguage>>,
}

/// A TypeScript file that the compiler writes into
/// `__isograph/plugins/<plugin>`. The file has the functions of fields and
/// steps, or the type of an `EntityBody::Opaque`.
///
/// Several functions of a plugin can return the same file, and it is written
/// once. Two files with the same name must have the same content. Otherwise the
/// compiler panics. A `/` in a name is a folder. Two names have to differ in
/// more than case, because some file systems do not distinguish them, and the
/// compiler does not check this.
#[derive(Clone, PartialEq)]
pub struct PluginFile<THostLanguage: HostLanguage> {
    name: PluginFileName,
    content: THostLanguage::Artifact,
}

impl<THostLanguage: HostLanguage> PluginFile<THostLanguage> {
    /// Makes a file whose path stays the same when its content changes. Use it
    /// for a file that the app or another file of the plugin imports. In the
    /// plugin `graphql`, `named("store", text)` is
    /// `__isograph/plugins/graphql/store.ts`.
    pub fn named(name: &str, content: THostLanguage::Artifact) -> Self {
        Self {
            name: name.intern().to(),
            content,
        }
    }

    /// Makes a file with a hash of its content in the name. In the plugin
    /// `graphql`, `hashed("requests/PetPage", text)` is
    /// `__isograph/plugins/graphql/requests/PetPage_e7c7e121ea050df0.ts`. Files
    /// with different contents never have the same name, so several functions
    /// can use one prefix.
    ///
    /// Use it for a file that only a field, a type or a step of the plugin
    /// points to. The compiler writes the new path into each import when the
    /// content changes. It does not do that for an import that the app or
    /// another file of the plugin contains.
    pub fn hashed(prefix: &str, content: THostLanguage::Artifact) -> Self {
        let hash = Sha256::digest(content.reference());
        Self::named(format!("{prefix}_{hash:.16x}").as_str(), content)
    }

    /// Points to the export `name` of this file, such as the function of a
    /// field. Return the file as well, in the same `WithFiles`. The compiler
    /// does not read the text of the file, so only TypeScript reports an export
    /// that does not exist.
    pub fn export(&self, name: &str) -> PluginExport {
        PluginExport {
            file: self.name,
            name: name.intern().to(),
        }
    }

    /// The path of the file in the folder of the plugin, without `.ts`.
    pub fn name(&self) -> PluginFileName {
        self.name
    }

    /// The text of the file, as it was passed to `named` or `hashed`.
    pub fn content(&self) -> &THostLanguage::Artifact {
        self.content.reference()
    }
}

/// A function or a type in a generated file of the plugin. `PluginFile::export`
/// makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PluginExport {
    file: PluginFileName,
    name: ExportName,
}

impl PluginExport {
    /// The name of the file, as `PluginFile::name` returns it.
    pub fn file(self) -> PluginFileName {
        self.file
    }

    /// The name of the export in the file.
    pub fn name(self) -> ExportName {
        self.name
    }
}

/// A field that a plugin defines. The app selects it like a field that an `iso`
/// literal declares. The name of the field is the argument `name` of
/// `Plugin::field`.
///
/// `field Pet.owner(kind: String) to Owner` has the `parent` `Pet`, one item in
/// `parameters` and the `target` `Owner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The text that the editor shows when somebody hovers over the field. It
    /// is Markdown, like the text of `@description` in a `field` literal.
    pub description: Option<DescriptionValue>,
    /// The type before the dot. For a field on every type, this is a type
    /// parameter, such as `T` in `field<T> T.log`.
    pub parent: IsoType,
    /// The type parameters after the name, such as `U` in
    /// `field<T> T.get<U>(key: U)`. Those of the parent, such as `T`, are not
    /// in this list.
    pub type_parameters: Vec<TypeParameterName>,
    /// The parameters, in the order in which a selection passes the arguments.
    pub parameters: Vec<FieldParameter>,
    /// The type after `to`, such as `Owner` in `field Pet.owner to Owner`. A
    /// selection can select from this type. `FieldType::from` takes an
    /// `IsoType`. `FieldType::Opaque(())` is a `_`, a part of the value whose
    /// type TypeScript takes from the function, as in `to Async<Result<_>>`.
    /// `None` is a field without `to`. Its type is `_`, so its value is what
    /// the function returns. `Cell<Owner>` says that the value is a cell of an
    /// `Owner`. A selection then selects from the `Owner` in the cell.
    pub target: Option<FieldType<()>>,
    /// `Disposable` is `@disposable` in a `field` literal. The function then
    /// returns a pair of the value and a cleanup.
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The function that constructs the value of the field. It receives and
    /// returns the same as the function of a `field` literal with this parent,
    /// `to` and directive. Its `data` is always `null`, because a field of a
    /// plugin has no selection set. Return its file in the same `WithFiles`.
    pub function: PluginExport,
}

/// One parameter of a field, such as `kind: String` in
/// `field Pet.owner(kind: String)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldParameter {
    /// The function of the field finds the value under this name in
    /// `parameters`.
    pub name: VariableName,
    /// The type after the colon, such as `String`.
    pub type_: IsoType,
    /// `Caller` is a parameter that each selection of the field passes.
    /// `Global` is `@global` in a `field` literal. The app passes such a value
    /// once, in the first argument of an entrypoint.
    pub source: ParameterSource,
    /// The text that the editor shows when somebody hovers over the field or
    /// over an argument for the parameter. It is Markdown.
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
pub struct PluginName(pub(crate) &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginFieldId {
    pub plugin: PluginName,
    pub owner: FieldOwner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginKeyId {
    pub plugin: PluginName,
    pub entity: EntityName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExportOfPlugin {
    pub plugin: PluginName,
    pub export: PluginExport,
}

/// Allows plugins of different types to be in one list. Every `Plugin` has this
/// trait already, so a plugin author does not implement it.
pub trait AnyPlugin<TProfile: CompilationProfile>: Debug + Sync {
    fn name(&self) -> &'static str;

    fn configured(
        &self,
        config: &serde_json::Value,
    ) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>>;
}

pub trait ConfiguredPlugin<TProfile: CompilationProfile> {
    fn files(&self) -> DiagnosticResult<Vec<PathBuf>>;

    fn entity(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TProfile::HostLanguage>>>;

    fn entity_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<EntityName>>;

    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TProfile::HostLanguage>>>;

    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>>;

    fn entity_location(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Option<DefinitionLocation>;

    fn field_location(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation>;

    fn errors(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>>;

    fn additions(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TProfile::HostLanguage>>;
}

impl<TPlugin: Plugin<TProfile::HostLanguage> + 'static, TProfile: CompilationProfile>
    AnyPlugin<TProfile> for TPlugin
{
    fn name(&self) -> &'static str {
        TPlugin::NAME
    }

    fn configured(
        &self,
        config: &serde_json::Value,
    ) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>> {
        let config = deserialize_config(config)?;
        let plugin = WithConfig::<TPlugin, TProfile::HostLanguage>(config).boxed();
        (plugin as Box<dyn ConfiguredPlugin<TProfile>>).wrap_ok()
    }
}

struct WithConfig<TPlugin: Plugin<THostLanguage>, THostLanguage: HostLanguage>(TPlugin::Config);

impl<TPlugin: Plugin<TProfile::HostLanguage>, TProfile: CompilationProfile>
    ConfiguredPlugin<TProfile> for WithConfig<TPlugin, TProfile::HostLanguage>
{
    fn files(&self) -> DiagnosticResult<Vec<PathBuf>> {
        TPlugin::files(self.0.reference())
    }

    fn entity(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TProfile::HostLanguage>>> {
        TPlugin::entity(db, client, self.0.reference(), name)
    }

    fn entity_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<EntityName>> {
        TPlugin::entity_names(db, client, self.0.reference())
    }

    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TProfile::HostLanguage>>> {
        TPlugin::field(db, client, self.0.reference(), owner, name)
    }

    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        TPlugin::field_names(db, client, self.0.reference(), owner)
    }

    fn entity_location(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        TPlugin::entity_location(db, client, self.0.reference(), entity)
    }

    fn field_location(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        TPlugin::field_location(db, client, self.0.reference(), owner, name)
    }

    fn errors(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        TPlugin::errors(db, client, self.0.reference(), path)
    }

    fn additions(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TProfile::HostLanguage>> {
        TPlugin::additions(db, client, self.0.reference(), root)
    }
}

fn deserialize_config<TConfig: DeserializeOwned>(
    config: &serde_json::Value,
) -> Result<TConfig, Vec<String>> {
    let mut errors = Vec::new();
    let result = serde_ignored::deserialize::<_, _, TConfig>(config, |path| {
        errors.push(format!("unknown key `{path}`."));
    });
    match result {
        Ok(config) if errors.is_empty() => config.wrap_ok(),
        result => {
            errors.extend(result.err().map(|error| error.to_string()));
            errors.wrap_err()
        }
    }
}

/// The plugins that a compiler contains, such as
/// `&[&GraphQLPlugin, &MyPlugin]`. This is the argument of `isograph_cli::run`.
/// The order decides only which added step runs first, as `Addition` describes.
pub type Plugins<TProfile> = &'static [&'static dyn AnyPlugin<TProfile>];

pub(crate) fn plugin_with_config<TProfile: CompilationProfile>(
    plugins: Plugins<TProfile>,
    name: &str,
    config: &serde_json::Value,
) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>> {
    let Some(plugin) = plugins.iter().find(|plugin| plugin.name() == name) else {
        return format!("This compiler has no plugin `{name}`.")
            .wrap_vec()
            .wrap_err();
    };
    plugin.configured(config).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| format!("The config of the plugin `{name}` is not valid: {error}"))
            .collect()
    })
}

pub(crate) fn resolved_plugin_files<TProfile: CompilationProfile>(
    plugin: &dyn ConfiguredPlugin<TProfile>,
    name: &str,
    config_directory: CurrentWorkingDirectory,
) -> Result<Vec<RelativePathToSourceFile>, Vec<String>> {
    plugin
        .files()
        .map_err(|error| error.message.to_string().wrap_vec())?
        .iter()
        .map(|file| {
            resolved_plugin_file(config_directory, file).map_err(|reason| {
                let file = file.display();
                format!("The plugin `{name}` cannot read `{file}`, because {reason}.").wrap_vec()
            })
        })
        .collect()
}

/// Converts a path that `Plugin::files` returned into the path that
/// `file_contents` takes. Pass exactly the same path, such as the one in the
/// config.
///
/// This function panics if the database cannot have the path. That does not
/// happen for a path that `Plugin::files` returned, because the compiler then
/// reports an error in the config and calls no other function of the plugin.
pub fn plugin_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    file: &Path,
) -> RelativePathToSourceFile {
    let directory = config_directory(db)
        .expect("the compiler calls a plugin only if the database has the config directory");
    resolved_plugin_file(directory, file).unwrap_or_else(|reason| {
        let file = file.display();
        panic!("A plugin cannot read `{file}`, because {reason}.")
    })
}

fn resolved_plugin_file(
    config_directory: CurrentWorkingDirectory,
    file: &Path,
) -> Result<RelativePathToSourceFile, String> {
    let path = AbsolutePath::try_from(config_directory.as_path().join(file))
        .map_err(|error| error.to_string())?;
    relative_path_from_absolute_and_working_directory(config_directory, path.reference())
        .map_err(|error| error.to_string())
}

pub(crate) fn plugin_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> impl Iterator<Item = PluginName> {
    db.plugins().iter().map(|plugin| PluginName(plugin.name()))
}

pub(crate) struct PluginConfig<TProfile: CompilationProfile> {
    value: serde_json::Value,
    files: Vec<RelativePathToSourceFile>,
    plugin: Box<dyn ConfiguredPlugin<TProfile>>,
}

impl<TProfile: CompilationProfile> PartialEq for PluginConfig<TProfile> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.files == other.files
    }
}

#[memo]
pub(crate) fn plugin_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Result<Option<PluginConfig<TProfile>>, ()> {
    let config = compiler_config(db).as_ref().map_err(|_| ())?;
    let directory = config_directory(db).map_err(|_| ())?;
    config
        .plugins
        .get(plugin.0)
        .map(|value| {
            let configured = plugin_with_config(db.plugins(), plugin.0, value)?;
            let files = resolved_plugin_files(configured.as_ref(), plugin.0, directory)?;
            PluginConfig {
                value: value.clone(),
                files,
                plugin: configured,
            }
            .wrap_ok()
        })
        .transpose()
        .map_err(|_: Vec<String>| ())
}

pub(crate) fn plugin_config_has_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> bool {
    plugin_names(db).any(|plugin| plugin_config(db, plugin).is_err())
}

#[memo]
pub(crate) fn files_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Vec<RelativePathToSourceFile> {
    plugin_config(db, plugin)
        .iter()
        .flatten()
        .flat_map(|config| config.files.reference())
        .copied()
        .collect()
}

#[memo]
pub(crate) fn unreadable_plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Vec<String> {
    files_of_plugin(db, plugin)
        .iter()
        .filter_map(|path| {
            match db.try_get(DiskFile::id_for_key(path)) {
                Some(file) => {
                    let error = file.contents.as_ref().err()?;
                    format!(
                        "The plugin `{plugin}` cannot read `{path}`. {}",
                        error.message
                    )
                }
                None => {
                    format!("The plugin `{plugin}` needs the file `{path}`, which does not exist.")
                }
            }
            .wrap_some()
        })
        .collect()
}

pub(crate) fn plugin_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    name: EntityName,
) -> DiagnosticResult<Option<WithFiles<Entity, TProfile::HostLanguage>>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return None.wrap_ok();
    };
    config.plugin.entity(db, client, name)
}

pub(crate) fn plugin_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
) -> DiagnosticResult<Vec<EntityName>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return Vec::new().wrap_ok();
    };
    config.plugin.entity_names(db, client)
}

pub(crate) fn plugin_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
    name: SelectableName,
) -> DiagnosticResult<Option<WithFiles<Field, TProfile::HostLanguage>>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return None.wrap_ok();
    };
    config.plugin.field(db, client, owner, name)
}

fn plugin_field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
) -> DiagnosticResult<Vec<SelectableName>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return Vec::new().wrap_ok();
    };
    config.plugin.field_names(db, client, owner)
}

pub(crate) fn plugin_entity_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    entity: EntityName,
) -> Option<DefinitionLocation> {
    let config = plugin_config(db, plugin).as_ref().ok()?.as_ref()?;
    config.plugin.entity_location(db, client, entity)
}

pub(crate) fn plugin_field_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
    name: SelectableName,
) -> Option<DefinitionLocation> {
    let config = plugin_config(db, plugin).as_ref().ok()?.as_ref()?;
    config.plugin.field_location(db, client, owner, name)
}

/// The message is `None` when the error is in `plugin_definition_errors`.
pub(crate) fn check_plugin_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), Option<String>> {
    plugin_names(db).try_for_each(|plugin| {
        let entity = plugin_entity(db, client, plugin, name);
        entity.map(|_| ()).map_err(|error| {
            let names = plugin_entity_names(db, client, plugin);
            message_at_use(
                names.reference().wrap_some(),
                name.reference(),
                error.reference(),
            )
        })
    })
}

pub(crate) fn check_plugin_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> Result<(), Option<String>> {
    let owners = [owner, FieldOwner::EveryType].into_iter();
    let mut ids = owners.flat_map(|owner| plugin_names(db).map(move |plugin| (plugin, owner)));
    ids.try_for_each(|(plugin, owner)| {
        let field = plugin_field(db, client, plugin, owner, name);
        field.map(|_| ()).map_err(|error| {
            let names = possible_owners(db, client)
                .any(|other| other == owner)
                .to_option()
                .map(|()| plugin_field_names(db, client, plugin, owner));
            message_at_use(names.as_ref(), name.reference(), error.reference())
        })
    })
}

/// `names` is `None` for the fields of an owner that is not in
/// `possible_owners`, because nothing else reports their errors.
fn message_at_use<TName: PartialEq>(
    names: Option<&DiagnosticResult<Vec<TName>>>,
    name: &TName,
    error: &Diagnostic,
) -> Option<String> {
    let is_reported = match names {
        Some(Ok(names)) => names.contains(name),
        Some(Err(other)) => other == error,
        None => false,
    };
    (!is_reported)
        .to_option()
        .map(|()| error.message.to_string())
}

#[memo]
pub(crate) fn plugin_definition_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    file: Option<RelativePathToSourceFile>,
) -> Vec<(PluginName, Diagnostic)> {
    plugin_definition_errors_by_file(db, client)
        .get(file.reference())
        .cloned()
        .unwrap_or_default()
}

#[memo]
fn plugin_definition_errors_by_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<Option<RelativePathToSourceFile>, Vec<(PluginName, Diagnostic)>> {
    let of_entities = plugin_names(db).flat_map(|plugin| {
        let errors = match plugin_entity_names(db, client, plugin) {
            Ok(names) => names
                .into_iter()
                .filter_map(|name| plugin_entity(db, client, plugin, name).err())
                .collect(),
            Err(error) => error.wrap_vec(),
        };
        errors.into_iter().map(move |error| (plugin, error))
    });
    let of_fields = plugins_by_owner(db, client).flat_map(|PluginFieldId { plugin, owner }| {
        let errors = match plugin_field_names(db, client, plugin, owner) {
            Ok(names) => names
                .into_iter()
                .filter_map(|name| plugin_field(db, client, plugin, owner, name).err())
                .collect(),
            Err(error) => error.wrap_vec(),
        };
        errors.into_iter().map(move |error| (plugin, error))
    });
    let mut by_file = BTreeMap::<_, Vec<_>>::new();
    let errors = of_entities
        .chain(of_fields)
        .chain(addition_errors(db, client).iter().cloned());
    errors.for_each(|(plugin, error)| {
        let file = place_of_error(error.reference()).map(|(file, _)| file);
        by_file.entry(file).or_default().push((plugin, error));
    });
    by_file
}

/// A memo, so that an edit of a `fn` does not ask the plugins about all their
/// entities and fields again.
#[memo]
fn addition_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<(PluginName, Diagnostic)> {
    let is_a_plugin_on =
        plugin_names(db).any(|plugin| matches!(plugin_config(db, plugin), Ok(Some(_))));
    let texts = is_a_plugin_on
        .to_option()
        .map(|()| loadable_literals(db, client));
    texts
        .into_iter()
        .flatten()
        .copied()
        .filter(move |text| !loadable_has_errors(db, client, text.dereference()).dereference())
        .filter_map(move |text| plans_of_fns(db, client, std::iter::once(text)).ok())
        .flatten()
        .flat_map(move |plan| {
            plugin_names(db).filter_map(move |plugin| {
                let additions = plugin_additions(db, client, plugin, plan.clone());
                let error = additions.as_ref().err()?;
                (plugin, error.clone()).wrap_some()
            })
        })
        .collect()
}

fn plugins_by_owner<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = PluginFieldId> {
    possible_owners(db, client)
        .flat_map(|owner| plugin_names(db).map(move |plugin| PluginFieldId { plugin, owner }))
}

fn place_of_error(error: &Diagnostic) -> Option<(RelativePathToSourceFile, FileSpan)> {
    let Some(Location::Embedded(EmbeddedLocation { text_source, span })) = error.location else {
        return None;
    };
    let start = text_source.span.map_or(0, |source| source.start as usize);
    let span = LiteralSpan(span).in_file(IsoLiteralStartIndex(start));
    (text_source.relative_path_to_source_file, span).wrap_some()
}

pub(crate) fn without_repeated<L: PartialEq>(
    errors: impl Iterator<Item = Diagnostic<L>>,
) -> Vec<Diagnostic<L>> {
    errors.fold(Vec::new(), |mut distinct, error| {
        if !distinct.contains(error.reference()) {
            distinct.push(error);
        }
        distinct
    })
}

#[memo]
pub(crate) fn plugin_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<Diagnostic<FileSpan>> {
    let in_files = plugin_names(db)
        .filter(|plugin| files_of_plugin(db, plugin.dereference()).contains(path.reference()))
        .flat_map(|plugin| plugin_config(db, plugin).iter().flatten())
        .flat_map(|config| config.plugin.errors(db, client, path));
    let definitions = plugin_definition_errors(db, client, path.wrap_some()).iter();
    let of_definitions = definitions.filter_map(|(_, error)| {
        let (_, span) = place_of_error(error)?;
        error.clone().map_location(|_| span).wrap_some()
    });
    without_repeated(in_files.chain(of_definitions))
}

pub(crate) fn files_with_plugin_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = RelativePathToSourceFile> {
    let with_definition_errors = plugin_definition_errors_by_file(db, client).keys();
    plugin_names(db)
        .flat_map(|plugin| files_of_plugin(db, plugin))
        .copied()
        .filter(move |path| !plugin_errors_in_file(db, client, path.dereference()).is_empty())
        .chain(with_definition_errors.copied().flatten())
}

pub(crate) fn plugin_definition_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
) -> impl Iterator<Item = SelectableName> {
    let body = entity_of_plugin(db, client, owner)
        .and_then(|(_, entity)| entity_body(db, client, entity).as_ref()?.as_ref().ok());
    let keys = body.and_then(|body| match body {
        ConstructorShape::Record(keys) => keys.parsed().wrap_some(),
        ConstructorShape::Opaque | ConstructorShape::Wrapper | ConstructorShape::Enum(_) => None,
    });
    let keys = keys.into_iter().flat_map(BTreeMap::keys);
    let fields = plugin_names(db)
        .flat_map(move |plugin| plugin_field_names(db, client, plugin, owner))
        .flatten();
    keys.map(|key| key.unchecked_conversion()).chain(fields)
}

pub(crate) fn plugin_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> impl Iterator<Item = SelectableDefinitionId> {
    let key = entity_of_plugin(db, client, owner).filter(|(_, entity)| {
        let key = declared_key(
            db,
            client,
            entity.dereference(),
            name.unchecked_conversion(),
        );
        key.is_some()
    });
    let key = key
        .map(|(plugin, entity)| SelectableDefinitionId::PluginKey(PluginKeyId { plugin, entity }));
    let fields = plugin_names(db)
        .filter(move |plugin| {
            let field = plugin_field(db, client, plugin.dereference(), owner, name);
            matches!(field, Ok(Some(_)))
        })
        .map(move |plugin| SelectableDefinitionId::Plugin(PluginFieldId { plugin, owner }));
    key.into_iter().chain(fields)
}

fn entity_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
) -> Option<(PluginName, EntityName)> {
    let FieldOwner::Entity(entity) = owner else {
        return None;
    };
    match definitions_of_entity(db, client, entity).first()? {
        EntityDefinitionId::Plugin(plugin) => (plugin.dereference(), entity).wrap_some(),
        EntityDefinitionId::ReadOnly(_) | EntityDefinitionId::Literal(_) => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedStep {
    pub plugin: PluginName,
    pub addition: Addition,
}

#[memo]
fn plugin_additions_with_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    root: LoadablePlanKey,
) -> DiagnosticResult<WithFiles<Vec<Addition>, TProfile::HostLanguage>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return WithFiles {
            value: Vec::new(),
            files: Vec::new(),
        }
        .wrap_ok();
    };
    config.plugin.additions(db, client, root.reference())
}

#[memo]
fn plugin_additions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    root: LoadablePlanKey,
) -> DiagnosticResult<Vec<AddedStep>> {
    let additions = plugin_additions_with_files(db, client, plugin, root).clone_err()?;
    let additions = additions.value.iter().cloned();
    additions
        .map(|addition| AddedStep { plugin, addition })
        .collect::<Vec<_>>()
        .wrap_ok()
}

pub fn additions<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    root: &LoadablePlanKey,
) -> DiagnosticResult<impl Iterator<Item = &'db AddedStep>> {
    plugin_names(db)
        .map(|plugin| plugin_additions(db, client, plugin, root.clone()).clone_err())
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(|additions| additions.into_iter().flatten())
}

/// The plans can have no end if `loadable_has_errors`.
#[memo]
pub fn globals_of_steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<BTreeSet<(VariableName, IsoType, PluginName)>> {
    let mut globals = BTreeSet::new();
    for plan in plans_of_fns(db, client, std::iter::once(text))? {
        for added in additions(db, client, plan.reference())? {
            let of_step = added.addition.step.globals.iter();
            globals.extend(
                of_step.map(|(name, type_)| (name.dereference(), type_.clone(), added.plugin)),
            );
        }
    }
    globals.wrap_ok()
}

pub fn addition_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<impl Iterator<Item = (PluginName, &PluginFile<TProfile::HostLanguage>)>> {
    let plans = plans_of_fns(db, client, loadable_literals(db, client).iter().copied())?;
    let files = plugin_names(db).flat_map(|plugin| {
        plans.iter().map(move |plan| {
            let additions = plugin_additions_with_files(db, client, plugin, plan.clone());
            (plugin, additions.clone_err()?.files.as_slice()).wrap_ok()
        })
    });
    let files = files.collect::<DiagnosticResult<Vec<_>>>()?;
    files
        .into_iter()
        .flat_map(|(plugin, files)| files.iter().map(move |file| (plugin, file)))
        .wrap_ok()
}

fn plugins_text(plugins: &BTreeSet<PluginName>) -> String {
    let plugins = plugins
        .iter()
        .map(|plugin| format!("by the plugin `{plugin}`"))
        .collect::<Vec<_>>();
    plugins.join(" and ")
}

fn conflict_message(fields: &BTreeMap<(String, SelectableName), BTreeSet<PluginName>>) -> String {
    let mut definitions = fields
        .iter()
        .map(|((field, _), plugins)| (field, plugins_text(plugins)));
    if fields.len() == 1
        && let Some((field, plugins)) = definitions.next()
    {
        return format!("Field `{field}` is defined more than once, {plugins}.");
    }
    let names = fields.keys().map(|(_, name)| name);
    let problem = if names.collect::<BTreeSet<_>>().len() > 1 {
        "The names of these fields differ only in case"
    } else {
        "These fields have the same name, and a record can match more than one of them"
    };
    let definitions = definitions
        .map(|(field, plugins)| format!("`{field}` {plugins}"))
        .collect::<Vec<_>>();
    format!("{problem}: {}.", definitions.join(", "))
}

#[memo]
pub(crate) fn plugin_conflicts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<(String, BTreeSet<PluginName>)> {
    let mut conflicts = BTreeMap::<_, BTreeMap<_, BTreeSet<_>>>::new();
    for owner in possible_owners(db, client) {
        let names = plugin_definition_names(db, client, owner);
        for (lowercase_name, names) in names_by_key(names.map(|name| (lowercase(name), name))) {
            let fields = names
                .into_iter()
                .flat_map(|name| {
                    definitions_on(db, client, owner, name)
                        .map(move |(id, parent)| (id, name, parent))
                })
                .filter(|(id, _, _)| id.plugin().is_some())
                .collect::<Vec<_>>();
            let conflicts_with =
                |(id, name, parent): &(SelectableDefinitionId, SelectableName, &IsoType)| {
                    fields.iter().any(|(other_id, other_name, other_parent)| {
                        if other_name == name {
                            other_id != id
                                && iso_types::common_record(other_parent, parent).is_some()
                        } else {
                            FieldOwner::from(other_parent.dereference())
                                == FieldOwner::from(parent.dereference())
                        }
                    })
                };
            let in_conflict = fields.iter().filter(|field| conflicts_with(field));
            let owner = in_conflict
                .clone()
                .map(|(_, _, parent)| FieldOwner::from(parent.dereference()))
                .find(|owner| matches!(owner, FieldOwner::EveryType))
                .unwrap_or(owner);
            for (id, name, parent) in in_conflict {
                conflicts
                    .entry((owner, lowercase_name))
                    .or_default()
                    .entry((format!("{parent}.{name}"), name.dereference()))
                    .or_default()
                    .extend(id.plugin());
            }
        }
    }
    conflicts
        .into_values()
        .map(|fields| {
            let message = conflict_message(fields.reference());
            (message, fields.into_values().flatten().collect())
        })
        .collect()
}

pub(crate) fn plugin_entity_conflicts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (String, BTreeSet<PluginName>)> {
    entity_names(db, client).iter().filter_map(move |name| {
        let plugins = definitions_of_entity(db, client, name.dereference())
            .iter()
            .filter_map(|id| match id {
                EntityDefinitionId::Plugin(plugin) => plugin.dereference().wrap_some(),
                EntityDefinitionId::ReadOnly(_) | EntityDefinitionId::Literal(_) => None,
            })
            .collect::<BTreeSet<_>>();
        (plugins.len() > 1).to_option().map(|()| {
            let definitions = plugins_text(plugins.reference());
            let message = format!("Entity `{name}` is defined more than once, {definitions}.");
            (message, plugins)
        })
    })
}

fn part_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    mut scope: IndexSet<TypeParameterName>,
    type_parameters: &[TypeParameterName],
    types: impl Iterator<Item = (String, FieldType<()>)>,
) -> Vec<(String, String)> {
    let mut errors = Vec::new();
    for parameter in type_parameters {
        check_type_parameter_name(
            db,
            client,
            &mut scope,
            parameter.dereference(),
            &mut |error| {
                errors.push((format!("type parameter `{parameter}`"), error));
            },
        );
    }
    errors.extend(types.filter_map(|(part, type_)| {
        let error = check_type(db, client, scope.as_slice(), type_.reference()).err()??;
        (part, error).wrap_some()
    }));
    errors
}

pub(crate) fn plugin_entity_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (PluginName, String)> {
    let entities = plugin_names(db).flat_map(move |plugin| {
        let names = plugin_entity_names(db, client, plugin);
        names.into_iter().flatten().map(move |name| (plugin, name))
    });
    entities
        .filter_map(move |(plugin, name)| {
            let entity = plugin_entity(db, client, plugin, name).ok()??.value;
            let types = match entity.body.reference() {
                EntityBody::Opaque(_) => Vec::new(),
                EntityBody::Wrapper(type_) => (format!("payload `{type_}`"), type_).wrap_vec(),
                EntityBody::Struct(Struct { id, members }) => members
                    .iter()
                    .chain(id.as_ref().map(|(key, member)| (key, member)))
                    .map(|(key, Member { type_, .. })| (format!("key `{key}: {type_}`"), type_))
                    .collect(),
                EntityBody::Enum(Enum { variants, .. }) => variants
                    .iter()
                    .filter_map(|(name, variant)| {
                        let type_ = variant.payload.as_ref()?;
                        (format!("variant `{name}({type_})`"), type_).wrap_some()
                    })
                    .collect(),
            };
            let type_parameters = entity.type_parameters.as_slice();
            let types = types
                .into_iter()
                .map(|(part, type_)| (part, type_.clone().to()));
            let of_unwrappable = definition_of_plugin_entity(plugin, entity.reference())
                .unwrappable_error()
                .map(|(variant, error)| {
                    let part = match variant {
                        Some(variant) => format!("variant `{variant}`"),
                        None => format!("directive `@{}`", Directive::Unwrappable.name()),
                    };
                    (part, error)
                });
            let mut errors = part_errors(db, client, IndexSet::new(), type_parameters, types);
            if errors.is_empty() {
                errors.extend(of_unwrappable);
            }
            errors
                .into_iter()
                .map(|(part, error)| {
                    let message = format!(
                        "The plugin `{plugin}` gives the entity `{name}` the {part}. {error}"
                    );
                    (plugin, message)
                })
                .collect::<Vec<_>>()
                .wrap_some()
        })
        .flatten()
}

fn text_of_part(field: &Field, part: HeaderPart) -> String {
    match part {
        HeaderPart::ParentTypeParameter(name) | HeaderPart::TypeParameter(name) => {
            format!("type parameter `{name}`")
        }
        HeaderPart::Parameter(ParameterPart::Name(index) | ParameterPart::Type(index)) => {
            text_of_parameter(field.parameters[index].reference())
        }
    }
}

fn text_of_parameter(parameter: &FieldParameter) -> String {
    format!("parameter `{}: {}`", parameter.name, parameter.type_)
}

pub(crate) fn plugin_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (PluginName, String)> {
    plugins_by_owner(db, client)
        .flat_map(move |id| {
            let names = plugin_field_names(db, client, id.plugin, id.owner);
            names.into_iter().flatten().map(move |name| (id, name))
        })
        .filter_map(move |(id, name)| {
            let PluginFieldId { plugin, owner } = id;
            let field = plugin_field(db, client, plugin, owner, name).ok()??.value;
            let parent = field.parent.reference();
            let target = field.target.clone();
            let target = target.map(|type_| (format!("target `{type_}`"), type_));
            let of_parent = FieldType::from(parent.clone());
            let parameters = field
                .parameters
                .iter()
                .map(|parameter| (text_of_parameter(parameter), parameter.type_.clone().to()));
            let types = std::iter::once((format!("parent `{parent}`"), of_parent.clone()));
            let types = types.chain(target).chain(parameters);
            let type_parameters = field.type_parameters.as_slice();
            let written = format!("{parent}.{name}");
            let of_header = definition_of_plugin_field(plugin, field.reference())
                .header_errors(written.reference())
                .into_iter()
                .map(|(part, error)| (text_of_part(field.reference(), part), error));
            part_errors(
                db,
                client,
                type_parameters_in(of_parent.reference()),
                type_parameters,
                types,
            )
            .into_iter()
            .chain(of_header)
            .map(|(part, error)| {
                let message = format!(
                    "The plugin `{plugin}` gives the field `{written}` the {part}. {error}"
                );
                (plugin, message)
            })
            .collect::<Vec<_>>()
            .wrap_some()
        })
        .flatten()
}

#[cfg(test)]
mod tests {
    use pico::Database;
    use prelude::Postfix;

    use crate::declaration_index::definitions_of_name;
    use crate::test_profile::{CLIENT, TestHostLanguage, TestProfile, db_with_plugins, key};
    use crate::{ConfigFile, ConfigText, IsographDb, PluginFile};

    fn config(plugin_b: &str) -> String {
        format!(
            r#"{{ "source_files": ["src/**"], "plugins": {{ "a": [["Root", "silly"]], "b": {plugin_b} }} }}"#
        )
    }

    #[test]
    fn the_name_of_a_hashed_file_ends_with_the_hash_of_its_content() {
        let file = PluginFile::<TestHostLanguage>::hashed("requests/PetPage", String::new());
        assert_eq!(file.name(), "requests/PetPage_e3b0c44298fc1c14");
    }

    #[test]
    fn a_change_of_its_config_asks_a_plugin_again() {
        let mut db = db_with_plugins(config("[]").as_str(), &[]);
        let key = key("Root", "silly");
        let definition_count = |db: &IsographDb<TestProfile>| {
            definitions_of_name(db, CLIENT, key.entity(), key.selectable).len()
        };
        assert_eq!(definition_count(db.reference()), 1);
        db.set(ConfigFile::Readable(ConfigText::Json(config(
            r#"[["Root", "silly"]]"#,
        ))));
        assert_eq!(definition_count(db.reference()), 2);
    }
}
