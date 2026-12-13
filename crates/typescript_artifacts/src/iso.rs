use common_lang_types::DiagnosticResult;
use isograph_compiler::{ArtifactPath, CompilationProfile, IsographDb};
use pico_macros::memo;
use prelude::Postfix;

use crate::module::{
    FunctionSignature, FunctionType, ThrowingFunction, TypeAlias, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::printed;

const ISO_TS: &str = "iso.ts";

const IDENTITY_WITH_PARAM: &str = "IdentityWithParam";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

/// `iso.ts`.
#[memo]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> DiagnosticResult<(ArtifactPath, String)> {
    printed(iso_module())
}

/// `iso.ts`: `IdentityWithParam`, and one `iso` whose literal's resolver takes `any`.
fn iso_module() -> TypeScriptModule {
    TypeScriptModule {
        path: ArtifactPath(ISO_TS.to_owned()),
        imports: Vec::new(),
        items: vec![
            TypeScriptItem::TypeAlias(identity_with_param()),
            TypeScriptItem::ExportedThrowingFunction(ThrowingFunction {
                signature: FunctionSignature {
                    name: "iso".to_owned(),
                    params: param(
                        "_isographLiteralText",
                        TypeScriptType::Keyword(TypeScriptKeyword::String),
                    )
                    .wrap_vec(),
                    return_type: TypeScriptType::generic(
                        IDENTITY_WITH_PARAM,
                        TypeScriptType::Keyword(TypeScriptKeyword::Any).wrap_vec(),
                    ),
                },
                message: UNEXPECTED_INVOCATION.to_owned(),
            }),
        ],
    }
}

/// `type IdentityWithParam<TParam> = <TClientFieldReturn>(clientField: (param: TParam) =>
/// TClientFieldReturn) => (param: TParam) => TClientFieldReturn;`
fn identity_with_param() -> TypeAlias {
    let param_function = || {
        TypeScriptType::Function(
            FunctionType {
                type_params: Vec::new(),
                params: param("param", TypeScriptType::reference("TParam")).wrap_vec(),
                return_type: TypeScriptType::reference("TClientFieldReturn"),
            }
            .boxed(),
        )
    };
    TypeAlias {
        name: IDENTITY_WITH_PARAM.to_owned(),
        type_params: TypeParam("TParam".to_owned()).wrap_vec(),
        aliased: TypeScriptType::Function(
            FunctionType {
                type_params: TypeParam("TClientFieldReturn".to_owned()).wrap_vec(),
                params: param("clientField", param_function()).wrap_vec(),
                return_type: param_function(),
            }
            .boxed(),
        ),
    }
}

fn param(name: &str, type_: TypeScriptType) -> TypedName {
    TypedName {
        name: name.to_owned(),
        type_,
    }
}
