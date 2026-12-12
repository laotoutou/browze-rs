//! Helpers shared by the integration tests: a small OpenAPI schema checker (field drift between
//! our requests / mock responses and the vendored provider specs) and a minimal CDP websocket
//! client (proves a CDP URL really accepts a connection).

#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;

/// A vendored, trimmed provider spec from `tests/fixtures/specs/`.
pub struct Spec {
    doc: Value,
}

impl Spec {
    pub fn load(name: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/specs")
            .join(format!("{name}.json"));
        let doc = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        Self { doc }
    }

    fn operation(&self, method: &str, path: &str) -> &Value {
        let op = &self.doc["paths"][path][method];
        assert!(op.is_object(), "operation {method} {path} not in spec");
        op
    }

    /// Check a request body against the operation's JSON request schema (unknown keys fail).
    pub fn check_request(&self, method: &str, path: &str, body: &Value) {
        let schema =
            &self.operation(method, path)["requestBody"]["content"]["application/json"]["schema"];
        assert!(
            !schema.is_null(),
            "no JSON request body for {method} {path}"
        );
        let mut errors = Vec::new();
        self.check(schema, body, "$", true, &mut errors);
        assert!(
            errors.is_empty(),
            "{method} {path} request drifted from the spec:\n{}",
            errors.join("\n")
        );
    }

    /// Check a (mock) response against the operation's response schema for `status`.
    pub fn check_response(&self, method: &str, path: &str, status: u16, body: &Value) {
        let mut response = &self.operation(method, path)["responses"][status.to_string()];
        response = self.resolve(response);
        let schema = &response["content"]["application/json"]["schema"];
        assert!(
            !schema.is_null(),
            "no JSON {status} response for {method} {path}"
        );
        let mut errors = Vec::new();
        self.check(schema, body, "$", false, &mut errors);
        assert!(
            errors.is_empty(),
            "{method} {path} mock response does not match the spec:\n{}",
            errors.join("\n")
        );
    }

    fn resolve<'a>(&'a self, mut schema: &'a Value) -> &'a Value {
        while let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
            let mut node = &self.doc;
            for part in reference.trim_start_matches("#/").split('/') {
                node = &node[part];
            }
            assert!(!node.is_null(), "dangling $ref {reference}");
            schema = node;
        }
        schema
    }

    fn check(
        &self,
        schema: &Value,
        value: &Value,
        at: &str,
        strict: bool,
        errors: &mut Vec<String>,
    ) {
        let schema = self.resolve(schema);
        if value.is_null() && schema.get("nullable") == Some(&Value::Bool(true)) {
            return;
        }
        if let Some(all) = schema.get("allOf").and_then(Value::as_array) {
            for sub in all {
                self.check(sub, value, at, false, errors);
            }
        }
        for key in ["anyOf", "oneOf"] {
            if let Some(branches) = schema.get(key).and_then(Value::as_array) {
                let ok = branches.iter().any(|b| {
                    let mut e = Vec::new();
                    self.check(b, value, at, strict, &mut e);
                    e.is_empty()
                });
                if !ok {
                    errors.push(format!("{at}: matches no {key} branch: {value}"));
                }
            }
        }
        let types: Vec<&str> = match schema.get("type") {
            Some(Value::String(t)) => vec![t.as_str()],
            Some(Value::Array(ts)) => ts.iter().filter_map(Value::as_str).collect(),
            _ if schema.get("properties").is_some() => vec!["object"],
            _ => vec![],
        };
        if !types.is_empty() {
            let ok = types.iter().any(|t| match *t {
                "object" => value.is_object(),
                "array" => value.is_array(),
                "string" => value.is_string(),
                "integer" => value.is_i64() || value.is_u64(),
                "number" => value.is_number(),
                "boolean" => value.is_boolean(),
                "null" => value.is_null(),
                _ => true,
            });
            if !ok {
                errors.push(format!("{at}: expected {types:?}, got {value}"));
                return;
            }
        }
        if let Some(choices) = schema.get("enum").and_then(Value::as_array)
            && !choices.contains(value)
        {
            errors.push(format!("{at}: {value} not in enum"));
        }
        if let Some(n) = value.as_f64() {
            if let Some(min) = schema.get("minimum").and_then(Value::as_f64)
                && n < min
            {
                errors.push(format!("{at}: {n} < minimum {min}"));
            }
            if let Some(max) = schema.get("maximum").and_then(Value::as_f64)
                && n > max
            {
                errors.push(format!("{at}: {n} > maximum {max}"));
            }
        }
        if let (Some(items), Some(values)) = (schema.get("items"), value.as_array()) {
            for (i, v) in values.iter().enumerate() {
                self.check(items, v, &format!("{at}[{i}]"), strict, errors);
            }
        }
        if let Some(map) = value.as_object() {
            let props = schema.get("properties").and_then(Value::as_object);
            if let Some(required) = schema.get("required").and_then(Value::as_array) {
                for key in required.iter().filter_map(Value::as_str) {
                    if !map.contains_key(key) {
                        errors.push(format!("{at}: missing required '{key}'"));
                    }
                }
            }
            for (key, v) in map {
                let child = format!("{at}.{key}");
                match props.and_then(|p| p.get(key)) {
                    Some(sub) => self.check(sub, v, &child, strict, errors),
                    None => {
                        if let Some(extra) = schema.get("additionalProperties")
                            && extra.is_object()
                        {
                            self.check(extra, v, &child, strict, errors);
                        } else if props.is_some()
                            && schema.get("additionalProperties") != Some(&Value::Bool(true))
                            && (strict
                                || schema.get("additionalProperties") == Some(&Value::Bool(false)))
                        {
                            errors.push(format!("{child}: not in the spec"));
                        }
                    }
                }
            }
        }
    }
}

/// Connect to a CDP websocket URL and return the response to `Browser.getVersion`.
pub fn cdp_browser_version(ws_url: &str) -> Result<Value, String> {
    let rest = ws_url
        .strip_prefix("ws://")
        .ok_or_else(|| format!("not a ws:// URL: {ws_url}"))?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let mut stream = TcpStream::connect(host_port).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let handshake = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream
        .write_all(handshake.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).map_err(|e| e.to_string())?;
        head.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&head);
    if !head.starts_with("HTTP/1.1 101") {
        return Err(format!("no websocket upgrade: {head}"));
    }
    let payload = br#"{"id":1,"method":"Browser.getVersion"}"#;
    let mask = [0x12u8, 0x34, 0x56, 0x78];
    let mut frame = vec![0x81, 0x80 | payload.len() as u8];
    frame.extend_from_slice(&mask);
    frame.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    stream.write_all(&frame).map_err(|e| e.to_string())?;
    loop {
        let mut header = [0u8; 2];
        stream.read_exact(&mut header).map_err(|e| e.to_string())?;
        let opcode = header[0] & 0x0f;
        let mut len = u64::from(header[1] & 0x7f);
        if len == 126 {
            let mut ext = [0u8; 2];
            stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
            len = u64::from(u16::from_be_bytes(ext));
        } else if len == 127 {
            let mut ext = [0u8; 8];
            stream.read_exact(&mut ext).map_err(|e| e.to_string())?;
            len = u64::from_be_bytes(ext);
        }
        let mut data = vec![0u8; len as usize];
        stream.read_exact(&mut data).map_err(|e| e.to_string())?;
        if opcode == 0x1 {
            let msg: Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
            if msg.get("id") == Some(&Value::from(1)) {
                return Ok(msg);
            }
        } else if opcode == 0x8 {
            return Err("websocket closed".into());
        }
    }
}

/// Whether a process (Unix: process group) still exists.
#[cfg(unix)]
pub fn group_alive(pgid: u32) -> bool {
    // SAFETY: signal 0 only checks for existence.
    unsafe { libc::kill(-(pgid as libc::pid_t), 0) == 0 }
}

#[cfg(unix)]
pub fn pid_alive(pid: u32) -> bool {
    // A zombie still answers kill(0); check its state in /proc where available.
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        return !stat
            .rsplit_once(')')
            .is_some_and(|(_, rest)| rest.trim_start().starts_with('Z'));
    }
    // SAFETY: signal 0 only checks for existence.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

/// Wait until `cond` is true or `timeout` passes.
pub fn wait_until(timeout: Duration, mut cond: impl FnMut() -> bool) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    cond()
}
