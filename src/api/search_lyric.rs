use super::Query;
use crate::error::Result;
/// 按歌词搜索
/// 对应 Node.js module/search_lyric.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 按歌词搜索
    /// 对应 /search/lyric
    ///
    /// 参数：keyword / keywords 歌词片段, limit 返回数量（默认 30）, offset 偏移量（默认 0）
    pub async fn search_lyric(&self, query: &Query) -> Result<ApiResponse> {
        let keyword = query
            .get("keyword")
            .filter(|s| !s.is_empty())
            .or_else(|| query.get("keywords").filter(|s| !s.is_empty()))
            .unwrap_or("");
        let data = json!({
            "keyword": keyword,
            "limit": query.get_i64("limit", 30),
            "offset": query.get_i64("offset", 0)
        });
        self.request(
            "/api/search/resource/lyric",
            data,
            query.to_option(CryptoType::Weapi),
        )
        .await
    }
}
