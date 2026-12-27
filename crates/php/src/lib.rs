use ext_php_rs::prelude::*;

/// Versão da extensão.
#[php_function]
pub fn datastat_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.function(wrap_function!(datastat_version))
}
