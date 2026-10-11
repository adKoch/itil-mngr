use serde_json::Value;

/// What a command answers with: a text for people and the same facts as one JSON object.
pub trait Report {
    fn human(&self) -> String;
    fn json(&self) -> Value;
}
