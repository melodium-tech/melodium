//! Every return shape `#[web_api]` converts must compile. Kept out of `src/` itself, where
//! `tests/web_exports.rs` would ask for it in `web_exports!`.

use crate::ApiResult;
use melodium_api_types::Uuid;

pub struct Shapes;

#[melodium_api_web_macro::web_api(export = "Shapes")]
impl Shapes {
    pub async fn set_token(&self, _token: &str) -> ApiResult<()> {
        Ok(())
    }

    pub async fn unset_token(&self) -> ApiResult<()> {
        Ok(())
    }

    pub async fn shape_uuid(&self) -> ApiResult<Uuid> {
        Ok(Uuid::nil())
    }

    pub async fn shape_option_uuid(&self) -> ApiResult<Option<Uuid>> {
        Ok(Some(Uuid::nil()))
    }

    pub async fn shape_vec_uuid(&self) -> ApiResult<Vec<Uuid>> {
        Ok(vec![Uuid::nil()])
    }

    pub async fn shape_vec_string(&self) -> ApiResult<Vec<String>> {
        Ok(vec!["a".to_string()])
    }

    pub async fn shape_unit(&self) -> ApiResult<()> {
        Ok(())
    }
}

crate::web_class!(WebShapes, "Shapes", Shapes, |_url| Shapes);

__web_api_melodium_api_client_Shapes_shapes!(WebShapes, "Shapes");

#[test]
fn shapes_compile() {
    // Compiling this module is the test.
}
