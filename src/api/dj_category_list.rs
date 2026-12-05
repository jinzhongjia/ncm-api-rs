use super::Query;
use crate::error::Result;
/// 播客分类列表（新版）
/// 对应 Node.js module/dj_category_list.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 播客分类树（一级分类 + 全部子分类），无需登录
    /// 对应 /dj/category/list
    pub async fn dj_category_list(&self, query: &Query) -> Result<ApiResponse> {
        self.request(
            "/api/dj/radio/category/list",
            json!({}),
            query.to_option(CryptoType::Xeapi),
        )
        .await
    }
}
