use super::Query;
use crate::error::Result;
/// 看广告免费听歌 - 领取免费听权益
/// 对应 Node.js module/ad_listening_rights_gain.js
use crate::request::{ApiClient, ApiResponse, CheckToken, CryptoType};
use serde_json::{json, Map, Value};

/// 字段可能是 JSON 字符串也可能是对象
fn as_object(v: Option<&Value>) -> Map<String, Value> {
    match v {
        Some(Value::String(s)) => serde_json::from_str::<Value>(s)
            .ok()
            .and_then(|parsed| parsed.as_object().cloned())
            .unwrap_or_default(),
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    }
}

fn non_empty_str(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn parse_query_i64(query: &Query, key: &str) -> Option<i64> {
    query
        .get(key)
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<i64>().ok())
}

fn parse_value_i64(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) if !s.is_empty() => s.parse::<i64>().ok(),
        _ => None,
    }
}

fn resolve_i64(query: &Query, hint: &Map<String, Value>, key: &str) -> Option<i64> {
    parse_query_i64(query, key).or_else(|| parse_value_i64(hint.get(key)))
}

/// 从 `/ad/get` 响应中补齐未显式传入的广告权益参数
struct AdContext {
    req_uid: String,
    context_info: Option<String>,
    creative_type: Option<String>,
    general_rights_info: Option<String>,
    hint: Map<String, Value>,
}

impl AdContext {
    fn from_query(query: &Query) -> Self {
        Self {
            req_uid: query
                .get("reqUid")
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_default(),
            context_info: query.get("contextInfo").map(str::to_string),
            creative_type: query.get("creativeType").map(str::to_string),
            general_rights_info: query.get("generalRightsInfo").map(str::to_string),
            hint: Map::new(),
        }
    }

    fn needs_ad_fetch(&self) -> bool {
        self.req_uid.is_empty() || self.context_info.is_none() || self.creative_type.is_none()
    }

    fn apply_ad_response(&mut self, body: &Value) {
        let Some(ad) = body
            .get("ads")
            .and_then(Value::as_object)
            .and_then(|m| m.values().next())
        else {
            return;
        };

        let ext = as_object(ad.get("extJson"));
        let ext_map = as_object(ad.get("adExtMap"));

        if self.req_uid.is_empty() {
            self.req_uid = non_empty_str(ext.get("contextInfo").and_then(|v| v.get("req_id")))
                .or_else(|| non_empty_str(ext_map.get("req_id")))
                .or_else(|| non_empty_str(ad.pointer("/adLogId/requestId")))
                .or_else(|| non_empty_str(ad.get("reqId")))
                .or_else(|| non_empty_str(body.pointer("/extra/reqId")))
                .unwrap_or_default();
        }

        if self.context_info.is_none() {
            let ci = ext
                .get("contextInfo")
                .or_else(|| ad.pointer("/adLogId/contextInfo"))
                .or_else(|| ad.get("showContext"));
            if let Some(val) = ci.filter(|v| !v.is_null()) {
                self.context_info = Some(match val {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                });
            }
        }

        if self.creative_type.is_none() {
            self.creative_type = non_empty_str(ad.get("creativeType"));
        }

        if self.general_rights_info.is_none() {
            if let Some(val) = ad
                .get("generalRightsInfo")
                .filter(|v| !v.is_null() && v.as_str() != Some(""))
            {
                self.general_rights_info = Some(match val {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                });
            }
        }

        // 实测 v9.5.61：generalRightsInfo 优先级高于兜底字段 listeningRightHintInfo
        let hint_cfg = as_object(ad.get("listeningRightHintInfo"));
        let gri = as_object(ad.get("generalRightsInfo"));
        self.hint.extend(hint_cfg);
        self.hint.extend(gri);
    }

    fn build_rights_param(&self, query: &Query, now_ms: i64) -> Map<String, Value> {
        let rights_gain_method = resolve_i64(query, &self.hint, "rightsGainMethod")
            .filter(|&v| v != 0)
            .unwrap_or(2);
        let creative_type = self
            .creative_type
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(36);

        let mut param = Map::new();
        param.insert("reqUid".into(), json!(self.req_uid));
        param.insert(
            "exposureTime".into(),
            json!(parse_query_i64(query, "exposureTime").unwrap_or(now_ms)),
        );
        if let Some(uid) = parse_query_i64(query, "uid") {
            param.insert("userId".into(), json!(uid));
        }
        param.insert(
            "clickTime".into(),
            json!(parse_query_i64(query, "clickTime").unwrap_or(now_ms)),
        );
        if let Some(v) = resolve_i64(query, &self.hint, "extraRightsType") {
            param.insert("extraRightsType".into(), json!(v));
        }
        param.insert(
            "playContinuously".into(),
            json!(query.get_bool("playContinuously", false)),
        );
        if let Some(v) = resolve_i64(query, &self.hint, "source") {
            param.insert("source".into(), json!(v));
        }
        param.insert("creativeType".into(), json!(creative_type));
        param.insert("rightsGainMethod".into(), json!(rights_gain_method));
        for key in [
            "extraRightsGainMethod",
            "extraRightsGainDuration",
            "nextRightsGainDuration",
            "rightsGainType",
            "rightsGainDuration",
        ] {
            if let Some(v) = resolve_i64(query, &self.hint, key) {
                param.insert(key.into(), json!(v));
            }
        }
        if let Some(v) = parse_query_i64(query, "gainMethodStep") {
            param.insert("gainMethodStep".into(), json!(v));
        }
        if let Some(ref gri) = self.general_rights_info {
            param.insert("generalRightsInfo".into(), json!(gri));
        }
        if let Some(v) = query
            .get("rightsExtJson")
            .filter(|s| !s.is_empty())
            .map(|s| Value::String(s.to_string()))
            .or_else(|| {
                self.hint
                    .get("rightsExtJson")
                    .filter(|v| !v.is_null() && v.as_str() != Some(""))
                    .cloned()
            })
        {
            param.insert("rightsExtJson".into(), v);
        }
        if let Some(app_info) = query
            .get("appInfo")
            .filter(|s| !s.is_empty())
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
        {
            param.insert("appInfo".into(), app_info);
        }
        if let Some(ref ci) = self.context_info {
            param.insert("contextInfo".into(), json!(ci));
        }
        if let Some(v) = parse_query_i64(query, "installed") {
            param.insert("installed".into(), json!(v));
        }
        if rights_gain_method == 3 || rights_gain_method == 6 {
            param.insert(
                "sniffTime".into(),
                json!(parse_query_i64(query, "sniffTime").unwrap_or(now_ms)),
            );
        }
        param
    }
}

impl ApiClient {
    /// 看广告免费听歌 - 领取免费听权益（需登录）
    /// 对应 /ad/listening/rights/gain
    ///
    /// 未传 `reqUid` / `contextInfo` / `creativeType` 时自动调用 `/ad/get` 获取广告并补齐字段。
    pub async fn ad_listening_rights_gain(&self, query: &Query) -> Result<ApiResponse> {
        let now_ms = chrono::Utc::now().timestamp_millis();
        let mut ctx = AdContext::from_query(query);

        if ctx.needs_ad_fetch() {
            let mut ad_query = query.clone();
            if ad_query.get("type_ids").is_none_or(str::is_empty) {
                ad_query
                    .params
                    .insert("type_ids".into(), r#"["400002_0"]"#.into());
            }
            if let Ok(ad_res) = self.ad_get(&ad_query).await {
                ctx.apply_ad_response(&ad_res.body);
            }
        }

        let rights_param = ctx.build_rights_param(query, now_ms);
        let data = json!({
            "reqParam": Value::Object(rights_param).to_string()
        });
        let res = self
            .request(
                "/api/ad/listening/rights/gain",
                data,
                query.to_option_token(CryptoType::Xeapi, CheckToken::V3),
            )
            .await?;

        Ok(ApiResponse {
            status: 200,
            body: json!({
                "code": 200,
                "data": res.body,
            }),
            cookie: res.cookie,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ad_context_extract_and_build_param() {
        let query = Query::new().param("uid", "12345");
        let mut ctx = AdContext::from_query(&query);
        assert!(ctx.needs_ad_fetch());

        let ad_body = json!({
            "ads": {
                "400002_0": {
                    "creativeType": 36,
                    "extJson": r#"{"contextInfo":{"req_id":"req_abc","scene":"free"}}"#,
                    "generalRightsInfo": r#"{"rightsGainMethod":6,"extraRightsType":2,"rightsGainDuration":1800}"#
                }
            }
        });
        ctx.apply_ad_response(&ad_body);

        let param = ctx.build_rights_param(&query, 1_700_000_000_000);
        assert_eq!(param.get("reqUid"), Some(&json!("req_abc")));
        assert_eq!(param.get("userId"), Some(&json!(12345)));
        assert_eq!(param.get("creativeType"), Some(&json!(36)));
        assert_eq!(param.get("rightsGainMethod"), Some(&json!(6)));
        assert_eq!(param.get("extraRightsType"), Some(&json!(2)));
        assert_eq!(param.get("rightsGainDuration"), Some(&json!(1800)));
        assert_eq!(param.get("sniffTime"), Some(&json!(1_700_000_000_000_i64)));
        assert_eq!(param.get("playContinuously"), Some(&json!(false)));
        assert!(param.get("contextInfo").and_then(Value::as_str).is_some());
        assert!(param.get("installed").is_none());
    }

    #[test]
    fn test_ad_context_query_overrides_hint() {
        let query = Query::new()
            .param("reqUid", "manual_req")
            .param("contextInfo", "{}")
            .param("creativeType", "40")
            .param("rightsGainMethod", "2")
            .param("playContinuously", "true");
        let ctx = AdContext::from_query(&query);
        assert!(!ctx.needs_ad_fetch());

        let param = ctx.build_rights_param(&query, 1_700_000_000_000);
        assert_eq!(param.get("reqUid"), Some(&json!("manual_req")));
        assert_eq!(param.get("creativeType"), Some(&json!(40)));
        assert_eq!(param.get("rightsGainMethod"), Some(&json!(2)));
        assert_eq!(param.get("playContinuously"), Some(&json!(true)));
        assert!(param.get("sniffTime").is_none());
    }
}
