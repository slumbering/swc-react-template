#![allow(clippy::not_unsafe_ptr_arg_deref)]

use swc_core::{
    ecma::{ast::Program, visit::VisitMutWith},
    plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

#[plugin_transform]
fn swc_plugin(mut program: Program, data: TransformPluginProgramMetadata) -> Program {
    let config = serde_json::from_str::<Option<react_remove_proptypes::Config>>(
        &data
            .get_transform_plugin_config()
            .expect("failed to get plugin config for react-remove-proptypes"),
    )
    .ok()
    .flatten()
    .unwrap_or(react_remove_proptypes::Config::All(true));

    let mut visitor = react_remove_proptypes::react_remove_proptypes(config);
    program.visit_mut_with(&mut visitor);
    program
}