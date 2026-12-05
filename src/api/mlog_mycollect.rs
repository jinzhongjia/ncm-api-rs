use super::Query;
use crate::error::Result;
/// 我收藏的播客（Mlog）——按时间倒序分页
/// 对应 Node.js module/mlog_mycollect.js
use crate::request::{ApiClient, ApiResponse, CryptoType};
use serde_json::json;

impl ApiClient {
    /// 我收藏的播客（Mlog），按时间倒序分页（需登录）
    /// 对应 /mlog/mycollect
    ///
    /// 参数：time 分页游标（默认 -1 表示从最新一条开始），limit 数量（默认 30），type 动态类型（默认 3）
    pub async fn mlog_mycollect(&self, query: &Query) -> Result<ApiResponse> {
        let time = query.get("time").filter(|s| !s.is_empty()).unwrap_or("-1");
        let data = json!({
            "time": time,
            "limit": query.get_i64("limit", 30),
            "mlogType": query.get_i64("type", 3)
        });
        self.request(
            "/api/mlog/mycollect/bytime/get",
            data,
            query.to_option(CryptoType::Xeapi),
        )
        .await
    }
}
