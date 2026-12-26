use serde_json::Value;

pub fn is_stop_reply(line: &str, id: u64) -> bool {
    serde_json::from_str::<Value>(line).is_ok_and(|reply| {
        reply.get("id").and_then(Value::as_u64) == Some(id)
            && reply.get("result").is_some_and(Value::is_object)
            && reply.get("error").is_none()
    })
}
