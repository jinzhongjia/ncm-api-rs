use super::Query;
use crate::error::Result;
/// 新版单曲搜索（分页）
/// 对应 Node.js module/search_song_list_page.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 新版单曲搜索（分页）
    /// 对应 /search/song/list/page
    ///
    /// 参数：keyword / keywords 搜索关键词, limit 返回数量（默认 30）, offset 偏移量（默认 0）, scene 场景（默认 normal）
    pub async fn search_song_list_page(&self, query: &Query) -> Result<ApiResponse> {
        let keyword = query
            .get("keyword")
            .filter(|s| !s.is_empty())
            .or_else(|| query.get("keywords").filter(|s| !s.is_empty()))
            .unwrap_or("");
        let scene = query
            .get("scene")
            .filter(|s| !s.is_empty())
            .unwrap_or("normal");
        let data = json!({
            "keyword": keyword,
            "limit": query.get_i64("limit", 30),
            "offset": query.get_i64("offset", 0),
            "scene": scene
        });
        self.request(
            "/api/search/song/list/page",
            data,
            query.to_option(CryptoType::Weapi),
        )
        .await
    }
}
