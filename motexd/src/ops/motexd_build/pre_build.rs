use super::GlobalContext;

pub fn create_use_package_from_depency(gctx: &GlobalContext) {
    if let Some(p) = gctx.project_config.get() {
        let depency = &p.dependences;
    }
}
