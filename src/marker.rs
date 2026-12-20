use crate::{Error, Result};
pub fn op(s: &str) -> Result<&str> {
    if uuid::Uuid::parse_str(s).is_ok_and(|id| id.to_string() == s) {
        Ok(s)
    } else {
        Err(Error::Invalid)
    }
}
pub fn literal(s: &str) -> Result<String> {
    if s.trim() != s
        || s.is_empty()
        || s.len() > 4000
        || s.chars().any(char::is_control)
        || s.starts_with("Cortex v")
    {
        return Err(Error::Invalid);
    }
    Ok(s.chars()
        .map(|c| {
            if c.is_ascii_punctuation() {
                format!("&#{};", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect())
}
pub fn opener(p: &[String]) -> Option<(String, &str, &str)> {
    let [parts @ .., source, marker] = p else {
        return None;
    };
    let text = parts.join("\n\n");
    let source = source.strip_prefix("Source: ")?;
    let id = op(marker.strip_prefix("Cortex v1 remember op=")?).ok()?;
    if text.trim().is_empty() || source.trim().is_empty() {
        return None;
    }
    Some((text, source, id))
}
