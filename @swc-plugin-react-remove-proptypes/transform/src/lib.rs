use serde::Deserialize;
use swc_ecma_ast::*;
use swc_ecma_visit::{noop_visit_mut_type, VisitMut, VisitMutWith};

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Config {
    All(bool),
    WithOptions(Options),
}

impl Config {
    pub fn truthy(&self) -> bool {
        match self {
            Config::All(b) => *b,
            Config::WithOptions(_) => true,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    #[serde(default = "default_true")]
    pub remove_import: bool,
    
    #[serde(default = "default_properties")]
    pub properties: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_properties() -> Vec<String> {
    vec!["propTypes".to_string(), "defaultProps".to_string()]
}

pub fn react_remove_proptypes(config: Config) -> RemovePropTypes {
    let options = match config {
        Config::WithOptions(opts) => opts,
        Config::All(true) => Options {
            remove_import: true,
            properties: default_properties(),
        },
        Config::All(false) => Options {
            remove_import: false,
            properties: vec![],
        },
    };

    RemovePropTypes {
        remove_import: options.remove_import,
        properties: options.properties,
    }
}

pub struct RemovePropTypes {
    remove_import: bool,
    properties: Vec<String>,
}

impl RemovePropTypes {
    fn is_proptypes_import(&self, src: &str) -> bool {
        src == "prop-types"
    }

    fn should_remove_property(&self, name: &str) -> bool {
        self.properties.iter().any(|prop| prop == name)
    }
}

impl VisitMut for RemovePropTypes {
    noop_visit_mut_type!();

    fn visit_mut_module_items(&mut self, items: &mut Vec<ModuleItem>) {
        items.retain(|item| {
            match item {
                // Remove prop-types imports
                ModuleItem::ModuleDecl(ModuleDecl::Import(import)) if self.remove_import => {
                    !self.is_proptypes_import(&import.src.value)
                }
                // Remove propTypes/defaultProps assignments at module level
                ModuleItem::Stmt(Stmt::Expr(ExprStmt { expr, .. })) => {
                    !matches!(
                        &**expr,
                        Expr::Assign(AssignExpr {
                            left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
                                prop: MemberProp::Ident(ident),
                                ..
                            })),
                            ..
                        }) if self.should_remove_property(&ident.sym)
                    )
                }
                _ => true
            }
        });

        items.visit_mut_children_with(self);
    }

    fn visit_mut_stmts(&mut self, stmts: &mut Vec<Stmt>) {
        stmts.retain(|stmt| {
            !matches!(
                stmt,
                Stmt::Expr(ExprStmt { expr, .. })
                    if matches!(
                        &**expr,
                        Expr::Assign(AssignExpr {
                            left: AssignTarget::Simple(SimpleAssignTarget::Member(MemberExpr {
                                prop: MemberProp::Ident(ident),
                                ..
                            })),
                            ..
                        }) if self.should_remove_property(&ident.sym)
                    )
            )
        });

        stmts.visit_mut_children_with(self);
    }

    fn visit_mut_class_members(&mut self, members: &mut Vec<ClassMember>) {
        members.retain(|member| {
            !matches!(
                member,
                ClassMember::ClassProp(ClassProp {
                    key: PropName::Ident(ident),
                    ..
                }) if self.should_remove_property(&ident.sym)
            )
        });

        members.visit_mut_children_with(self);
    }

    fn visit_mut_object_lit(&mut self, obj: &mut ObjectLit) {
        obj.props.retain(|prop| {
            match prop {
                PropOrSpread::Prop(prop_inner) => {
                    match &**prop_inner {
                        Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(ident),
                            ..
                        }) => !self.should_remove_property(&ident.sym),
                        _ => true,
                    }
                }
                _ => true,
            }
        });

        obj.visit_mut_children_with(self);
    }
}
