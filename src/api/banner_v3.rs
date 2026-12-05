use super::Query;
use crate::error::Result;
/// 首页轮播（v3）
/// 对应 Node.js module/banner_v3.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 首页轮播（v3）
    /// 对应 /banner/v3
    ///
    /// 参数：clientType 客户端类型（默认 android）
    pub async fn banner_v3(&self, query: &Query) -> Result<ApiResponse> {
        let client_type = query
            .get("clientType")
            .filter(|s| !s.is_empty())
            .unwrap_or("android");
        let data = json!({
            "clientType": client_type
        });
        self.request(
            "/api/banner/get/v3",
            data,
            query.to_option(CryptoType::Weapi),
        )
        .await
    }
}
