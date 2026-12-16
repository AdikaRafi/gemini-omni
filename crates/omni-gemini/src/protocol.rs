use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::form_urlencoded;
use uuid::Uuid;

use crate::models::ResolvedModel;

#[derive(Debug, Error)]
pub enum GeminiError {
    #[error("Gemini upstream rejected request: BardErrorInfo [{0}]")]
    BardError(String),
    #[error("HTTP error {status}: {body}")]
    Http { status: u16, body: String },
    #[error("transport error: {0}")]
    Transport(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationCursor {
    pub conversation_id: String,
    pub response_id: String,
    pub choice_id: String,
}

/// Returns the strict loopback upstream origin if `GEMINI_OMNI_LOOPBACK_UPSTREAM` is set to
/// `http://127.0.0.1:<port>`, otherwise returns `None` (production default: `https://gemini.google.com`).
pub fn loopback_upstream_override() -> Option<String> {
    let raw = std::env::var("GEMINI_OMNI_LOOPBACK_UPSTREAM").ok()?;
    let trimmed = raw.trim().trim_end_matches('/');
    let rest = trimmed.strip_prefix("http://127.0.0.1:")?;
    if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
        return Some(trimmed.to_owned());
    }
    None
}

pub fn build_stream_generate_url(auth_user: Option<&str>, gemini_bl: &str, reqid: u64) -> String {
    let base = loopback_upstream_override()
        .unwrap_or_else(|| "https://gemini.google.com".to_owned());
    let prefix = match auth_user {
        Some(u) if !u.trim().is_empty() => format!("/u/{}", u.trim()),
        _ => String::new(),
    };
    format!(
        "{base}{prefix}/_/BardChatUi/data/assistant.lamda.BardFrontendService/StreamGenerate?bl={gemini_bl}&hl=en&_reqid={reqid}&rt=c"
    )
}

pub fn build_stream_generate_body(
    prompt: &str,
    model: &ResolvedModel,
    file_refs: &[String],
    temporary_chats: bool,
    cursor: Option<&ConversationCursor>,
    xsrf_token: Option<&str>,
) -> String {
    let mut inner: Vec<serde_json::Value> = vec![serde_json::Value::Null; 102];

    if file_refs.is_empty() {
        inner[0] = serde_json::json!([prompt, 0, null, null, null, null, 0]);
    } else {
        let refs: Vec<serde_json::Value> = file_refs
            .iter()
            .map(|r| serde_json::json!([null, null, r]))
            .collect();
        inner[0] = serde_json::json!([prompt, 0, null, refs, null, null, 0]);
    }

    inner[1] = serde_json::json!(["en"]);
    inner[2] = match cursor {
        Some(c) => serde_json::json!([
            c.conversation_id,
            c.response_id,
            c.choice_id,
            null,
            null,
            null,
            null,
            null,
            null,
            ""
        ]),
        None => serde_json::json!(["", "", "", null, null, null, null, null, null, ""]),
    };
    inner[6] = serde_json::json!([0]);
    inner[7] = serde_json::json!(1);
    inner[10] = serde_json::json!(1);
    inner[11] = serde_json::json!(0);
    inner[17] = serde_json::json!([[model.think_mode]]);
    inner[18] = serde_json::json!(0);
    inner[27] = serde_json::json!(1);
    inner[30] = serde_json::json!([4]);
    if temporary_chats {
        inner[41] = serde_json::json!([1]);
        inner[45] = serde_json::json!(1);
    } else {
        inner[41] = serde_json::json!([2]);
    }
    inner[53] = serde_json::json!(0);
    inner[59] = serde_json::json!(Uuid::new_v4().to_string());
    inner[61] = serde_json::json!([]);
    inner[68] = serde_json::json!(1);
    inner[79] = serde_json::json!(model.mode_id);
    for (&k, &v) in &model.extra_fields {
        if k < inner.len() {
            inner[k] = serde_json::json!(v);
        }
    }

    let inner_str = serde_json::to_string(&inner).expect("serialize inner payload");
    let outer = serde_json::json!([null, inner_str]);
    let outer_str = serde_json::to_string(&outer).expect("serialize outer payload");

    let mut ser = form_urlencoded::Serializer::new(String::new());
    ser.append_pair("f.req", &outer_str);
    if let Some(at) = xsrf_token
        && !at.trim().is_empty()
    {
        ser.append_pair("at", at.trim());
    }
    ser.finish()
}

pub fn clean_text(text: &str, strip: bool) -> String {
    static CODE_REF_RE: OnceLock<Regex> = OnceLock::new();
    static CARD_RE: OnceLock<Regex> = OnceLock::new();
    static ELICIT_GROUP_RE: OnceLock<Regex> = OnceLock::new();
    static ELICIT_TAG_RE: OnceLock<Regex> = OnceLock::new();
    static STEP_OPEN_RE: OnceLock<Regex> = OnceLock::new();
    static STEPS_WRAP_RE: OnceLock<Regex> = OnceLock::new();
    static CITE_RE: OnceLock<Regex> = OnceLock::new();
    static MULTI_NL_RE: OnceLock<Regex> = OnceLock::new();

    let code_re = CODE_REF_RE.get_or_init(|| {
        Regex::new(r"(?s)```(?:python|javascript|text)\?code_(?:reference|stdout)&code_event_index=\d+\n.*?```\n?")
            .expect("valid code_ref regex")
    });
    let card_re = CARD_RE.get_or_init(|| {
        Regex::new(r"https?://googleusercontent\.com/(?:card|image_generation|youtube|map)_content/\d+\n?")
            .expect("valid card_content regex")
    });
    let elicit_group_re = ELICIT_GROUP_RE.get_or_init(|| {
        Regex::new(r"(?is)<ElicitationsGroup\b[^>]*>.*?</ElicitationsGroup>\s*")
            .expect("valid elicitations group regex")
    });
    let elicit_tag_re = ELICIT_TAG_RE.get_or_init(|| {
        Regex::new(r"(?i)</?Elicitations?(?:Group)?\b[^>]*/?>")
            .expect("valid elicitation tag regex")
    });
    let step_open_re = STEP_OPEN_RE.get_or_init(|| {
        Regex::new(r#"(?i)<Step\b[^>]*\btitle="([^"]+)"[^>]*>"#)
            .expect("valid step open regex")
    });
    let steps_wrap_re = STEPS_WRAP_RE.get_or_init(|| {
        Regex::new(r"(?i)</?(?:Steps|Step)\b[^>]*>")
            .expect("valid steps wrapper regex")
    });
    let cite_re = CITE_RE.get_or_init(|| {
        Regex::new(r"\s*\[cite:\s*[\d.,\s]+\]")
            .expect("valid cite regex")
    });
    let multi_nl_re = MULTI_NL_RE.get_or_init(|| {
        Regex::new(r"\n{3,}")
            .expect("valid multi newline regex")
    });

    let step1 = code_re.replace_all(text, "");
    let step2 = card_re.replace_all(&step1, "");
    let step3 = elicit_group_re.replace_all(&step2, "");
    let step4 = elicit_tag_re.replace_all(&step3, "");
    let step5 = step_open_re.replace_all(&step4, "\n#### $1\n");
    let step6 = steps_wrap_re.replace_all(&step5, "");
    let step7 = cite_re.replace_all(&step6, "");
    if strip {
        let step8 = multi_nl_re.replace_all(&step7, "\n\n");
        step8.trim().to_owned()
    } else {
        step7.into_owned()
    }
}

fn bard_error_code(raw: &str) -> Option<String> {
    static BARD_ERR_RE: OnceLock<Regex> = OnceLock::new();
    let re = BARD_ERR_RE.get_or_init(|| Regex::new(r"BardErrorInfo\s*\[(\d+)\]").unwrap());
    re.captures(raw)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

#[derive(Debug, Default)]
pub struct WrbLineResult {
    pub texts: Vec<String>,
    pub cursor: Option<ConversationCursor>,
    pub resolved_mode_category: Option<i64>,
    pub resolved_thinking_level: Option<i64>,
}

pub fn parse_wrb_line(line: &str) -> WrbLineResult {
    let mut out = WrbLineResult::default();
    if !line.contains("\"wrb.fr\"") {
        return out;
    }
    let Ok(arr) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
        return out;
    };
    let Some(inner_str) = arr.get(0).and_then(|v| v.get(2)).and_then(|v| v.as_str()) else {
        return out;
    };
    let Ok(inner) = serde_json::from_str::<serde_json::Value>(inner_str) else {
        return out;
    };
    let Some(inner_arr) = inner.as_array() else {
        return out;
    };

    let cid = inner_arr
        .get(1)
        .and_then(|v| v.get(0))
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let rid = inner_arr
        .get(1)
        .and_then(|v| v.get(1))
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let mut rcid: Option<String> = None;

    if let Some(parts) = inner_arr.get(4).and_then(|v| v.as_array()) {
        for part in parts {
            if let Some(p_arr) = part.as_array() {
                if rcid.is_none() {
                    rcid = p_arr.first().and_then(|v| v.as_str()).map(str::to_owned);
                }
                if let Some(texts) = p_arr.get(1).and_then(|v| v.as_array()) {
                    for t in texts {
                        if let Some(s) = t.as_str()
                            && !s.is_empty()
                        {
                            out.texts.push(s.to_owned());
                        }
                    }
                }
            }
        }
    }

    out.resolved_mode_category = inner_arr.get(58).and_then(|v| v.as_i64());
    out.resolved_thinking_level = inner_arr.get(59).and_then(|v| v.as_i64());

    if let (Some(conversation_id), Some(response_id), Some(choice_id)) = (cid, rid, rcid) {
        out.cursor = Some(ConversationCursor {
            conversation_id,
            response_id,
            choice_id,
        });
    }

    out
}

pub fn extract_response_text(raw: &str) -> Result<String, GeminiError> {
    if let Some(code) = bard_error_code(raw) {
        return Err(GeminiError::BardError(code));
    }
    let mut longest = String::new();
    for line in raw.lines() {
        let parsed = parse_wrb_line(line);
        for t in parsed.texts {
            if t.len() > longest.len() {
                longest = t;
            }
        }
    }
    Ok(clean_text(&longest, true))
}

#[derive(Debug, Default)]
pub struct WrbStreamParser {
    line_buf: String,
    emitted_raw: String,
    pub last_cursor: Option<ConversationCursor>,
    pub resolved_mode_category: Option<i64>,
    pub resolved_thinking_level: Option<i64>,
}

impl WrbStreamParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_chunk(&mut self, chunk: &str) -> Result<Vec<String>, GeminiError> {
        self.line_buf.push_str(chunk);
        if self.line_buf.contains("BardErrorInfo")
            && let Some(code) = bard_error_code(&self.line_buf)
        {
            return Err(GeminiError::BardError(code));
        }

        let mut deltas = Vec::new();
        while let Some(nl_idx) = self.line_buf.find('\n') {
            let line: String = self.line_buf.drain(..=nl_idx).collect();
            let parsed = parse_wrb_line(&line);
            if parsed.cursor.is_some() {
                self.last_cursor = parsed.cursor;
            }
            if parsed.resolved_mode_category.is_some() {
                self.resolved_mode_category = parsed.resolved_mode_category;
            }
            if parsed.resolved_thinking_level.is_some() {
                self.resolved_thinking_level = parsed.resolved_thinking_level;
            }
            for t in parsed.texts {
                if t == self.emitted_raw || self.emitted_raw.starts_with(&t) {
                    continue;
                }
                if let Some(suffix) = t.strip_prefix(&self.emitted_raw) {
                    let delta = clean_text(suffix, false);
                    self.emitted_raw = t;
                    if !delta.is_empty() {
                        deltas.push(delta);
                    }
                } else {
                    // Longest common char-boundary prefix so minor trailing revisions never crash stream
                    let common = common_char_prefix_bytes(&self.emitted_raw, &t);
                    let suffix = &t[common..];
                    let delta = clean_text(suffix, false);
                    self.emitted_raw = t;
                    if !delta.is_empty() {
                        deltas.push(delta);
                    }
                }
            }
        }
        Ok(deltas)
    }

    pub fn finish(&mut self) -> Result<Vec<String>, GeminiError> {
        if self.line_buf.is_empty() {
            return Ok(Vec::new());
        }
        self.line_buf.push('\n');
        self.push_chunk("")
    }
}

fn common_char_prefix_bytes(a: &str, b: &str) -> usize {
    let mut byte_idx = 0usize;
    for (ca, cb) in a.chars().zip(b.chars()) {
        if ca != cb {
            break;
        }
        byte_idx += ca.len_utf8();
    }
    byte_idx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::resolve_model;

    #[test]
    fn test_payload_and_short_utf8_stream_parsing() {
        let model = resolve_model("gemini-3.6-flash", "gemini-3.6-flash").unwrap();
        let body = build_stream_generate_body("halo", &model, &[], true, None, Some("xsrf_1"));
        assert!(body.contains("f.req="));
        assert!(body.contains("at=xsrf_1"));

        // Short response (< 200 chars!) + Indonesian UTF-8 + cursor extraction
        let inner1 = serde_json::json!([
            null,
            ["c_123", "r_456"],
            null,
            null,
            [["rc_789", ["Halo 😊"]]]
        ])
        .to_string();
        let line1 = serde_json::json!([["wrb.fr", null, inner1]]).to_string();
        let inner2 = serde_json::json!([
            null,
            ["c_123", "r_456"],
            null,
            null,
            [["rc_789", ["Halo 😊 dunia!"]]]
        ])
        .to_string();
        let line2 = serde_json::json!([["wrb.fr", null, inner2]]).to_string();

        let mut parser = WrbStreamParser::new();
        let d1 = parser.push_chunk(&format!("{line1}\n")).unwrap();
        assert_eq!(d1, vec!["Halo 😊"]);
        let d2 = parser.push_chunk(&format!("{line2}\n")).unwrap();
        assert_eq!(d2, vec![" dunia!"]);
        assert_eq!(
            parser.last_cursor,
            Some(ConversationCursor {
                conversation_id: "c_123".to_owned(),
                response_id: "r_456".to_owned(),
                choice_id: "rc_789".to_owned(),
            })
        );
    }

    #[test]
    fn test_bard_error_detected() {
        let mut parser = WrbStreamParser::new();
        let err = parser.push_chunk("[[[\"e\",1,null,null,null,[\"BardErrorInfo [7]\"]]]]\n");
        assert!(matches!(err, Err(GeminiError::BardError(c)) if c == "7"));
    }

    #[test]
    fn test_clean_text_strips_gemini_internal_tags() {
        let raw = "Ringkasan PC [cite: 1, 2.3].\n\n<ElicitationsGroup message=\"Mau cek lagi?\">\n  <Elicitation label=\"Cek GPU\" query=\"cek gpu\"/>\n</ElicitationsGroup>\n\n\n";
        let cleaned = clean_text(raw, true);
        assert_eq!(cleaned, "Ringkasan PC.");
        assert!(!cleaned.contains("Elicitation"));
        assert!(!cleaned.contains("[cite:"));

        let with_steps = "<Steps><Step title=\"Langkah 1\">Jalankan build</Step></Steps>";
        let cleaned_steps = clean_text(with_steps, true);
        assert_eq!(cleaned_steps, "#### Langkah 1\nJalankan build");
    }
}
