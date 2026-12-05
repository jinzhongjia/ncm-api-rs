use super::Query;
use crate::error::Result;
/// 搜索联想（App 移动端版：直 hit 歌曲卡 + 联想词 + 热搜/原唱标签）
/// 对应 Node.js module/search_suggest_mobile.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 搜索联想（App 移动端版）
    /// 对应 /search/suggest/mobile
    ///
    /// 注意：网易云接口参数名为 keyword（传 s 会返回 HTTP 400 空体），
    /// 与 search_suggest 的旧版 /api/search/suggest/keyword 不同。
    pub async fn search_suggest_mobile(&self, query: &Query) -> Result<ApiResponse> {
        let keyword = query
            .get("keyword")
            .filter(|s| !s.is_empty())
            .or_else(|| query.get("keywords").filter(|s| !s.is_empty()))
            .unwrap_or("");
        let data = json!({
            "keyword": keyword
        });
        self.request(
            "/api/search/suggest/keyword/get",
            data,
            query.to_option(CryptoType::Weapi),
        )
        .await
    }
}
