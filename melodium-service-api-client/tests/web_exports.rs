//! Every module with `#[web_api]` must be invoked by `web_exports!`, or its methods never reach
//! JavaScript.

use std::fs;
use std::path::Path;

#[test]
fn web_exports_lists_every_module_with_web_api() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = fs::read_to_string(src.join("lib.rs")).unwrap();
    let mut missing = Vec::new();
    let mut found = 0;
    for entry in fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_string_lossy().into_owned();
        let content = fs::read_to_string(&path).unwrap();
        if module == "lib" || !content.contains("web_api(") {
            continue;
        }
        found += 1;
        let invocation = format!("$crate::__web_api_melodium_service_api_client_Api_{module}!($target, $js_class);");
        if !lib.contains(&invocation) {
            missing.push(module);
        }
    }
    assert!(found > 0, "no module with #[web_api] found");
    assert!(
        missing.is_empty(),
        "modules missing from web_exports! in lib.rs: {missing:?}"
    );
}
