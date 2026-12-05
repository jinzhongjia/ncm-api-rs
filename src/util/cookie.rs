/// Cookie 工具函数
use std::collections::HashMap;

/// 将 cookie 字符串解析为 HashMap
pub fn cookie_to_json(cookie: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if cookie.is_empty() {
        return map;
    }
    for item in cookie.split(';') {
        // 只按第一个等号拆分，保留 Cookie 值中的等号（如 Base64 填充）
        if let Some((key, val)) = item.split_once('=') {
            let key = key.trim();
            if !key.is_empty() {
                map.insert(key.to_string(), val.trim().to_string());
            }
        }
    }
    map
}

/// 判断 cookie 字符串是否包含有效内容
pub fn has_cookie(cookie: Option<&str>) -> bool {
    cookie.is_some_and(|c| !c.trim().is_empty())
}

/// 从请求头 map 中不区分大小写地读取 Cookie 头
pub fn get_cookie_header(headers: &HashMap<String, String>) -> Option<&str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("cookie"))
        .map(|(_, v)| v.as_str())
        .filter(|v| !v.trim().is_empty())
}

/// 将 HashMap 拼回未 URL 编码的原始 cookie 字符串（供内部合并覆盖字段时避免重复编码）
pub(crate) fn cookie_map_to_raw_string(cookie: &HashMap<String, String>) -> String {
    cookie
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join("; ")
}

/// 将 HashMap 转换为 cookie 字符串
pub fn cookie_obj_to_string(cookie: &HashMap<String, String>) -> String {
    cookie
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("; ")
}

/// 从 cookie map 中获取指定 key 的值
pub fn get_cookie_value(cookie: &HashMap<String, String>, key: &str) -> Option<String> {
    cookie.get(key).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cookie_to_json() {
        let cookie = "name=value; foo=bar=baz==; empty=; =novalue";
        let map = cookie_to_json(cookie);
        assert_eq!(map.get("name").unwrap(), "value");
        assert_eq!(map.get("foo").unwrap(), "bar=baz==");
        assert_eq!(map.get("empty").unwrap(), "");
        assert!(!map.contains_key(""));
    }

    #[test]
    fn test_cookie_to_json_empty() {
        let map = cookie_to_json("");
        assert!(map.is_empty());
    }

    #[test]
    fn test_has_cookie_and_get_cookie_header() {
        assert!(!has_cookie(None));
        assert!(!has_cookie(Some("")));
        assert!(!has_cookie(Some("   ")));
        assert!(has_cookie(Some("MUSIC_U=abc")));

        let mut headers = HashMap::new();
        assert_eq!(get_cookie_header(&headers), None);
        headers.insert("Cookie".to_string(), "   ".to_string());
        assert_eq!(get_cookie_header(&headers), None);
        headers.insert("Cookie".to_string(), "MUSIC_U=abc==".to_string());
        assert_eq!(get_cookie_header(&headers), Some("MUSIC_U=abc=="));
    }

    #[test]
    fn test_cookie_obj_to_string() {
        let mut map = HashMap::new();
        map.insert("name".to_string(), "value".to_string());
        let s = cookie_obj_to_string(&map);
        assert!(s.contains("name=value"));
    }
}
