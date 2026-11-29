//! Tests of the lines written by `Loggable::log`.

use std::io::Write;
use std::sync::{Arc, Mutex};

use ap_2026_common_code_logging::{Dir, LogContext, Loggable, Source};
use shared::ShipId;

#[derive(Debug)]
struct Ping;

impl Loggable for Ping {
    fn kind(&self) -> &'static str {
        "Ping"
    }
}

/// In-memory destination for the log lines.
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("poisoned lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs `action` and returns what it logged on this thread.
fn capture(action: impl FnOnce()) -> String {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, action);
    let bytes = buffer.0.lock().expect("poisoned lock").clone();
    String::from_utf8(bytes).expect("logs are UTF-8")
}

fn context(source: Source) -> LogContext {
    LogContext {
        source,
        round: Some(12),
        dir: Dir::Recv,
        ship: Some(ShipId(3)),
    }
}

#[test]
fn writes_standard_fields() {
    let output = capture(|| Ping.log(context(Source::Admiralty)));

    for expected in [
        r#""level":"DEBUG""#,
        r#""target":"admiralty""#,
        r#""round":12"#,
        r#""ship":3"#,
        r#""dir":"recv""#,
        r#""kind":"Ping""#,
        r#""msg":"Ping""#,
    ] {
        assert!(output.contains(expected), "missing {expected} in {output}");
    }
}

#[test]
fn uses_one_target_per_source() {
    let cases = [
        (Source::Chart, "chart"),
        (Source::Cartographer, "cartographer"),
        (Source::Ship(ShipId(0)), "ship::0"),
        (Source::Ship(ShipId(1)), "ship::1"),
        (Source::Ship(ShipId(2)), "ship::2"),
        (Source::Ship(ShipId(3)), "ship::3"),
        (Source::Ship(ShipId(4)), "ship::4"),
        (Source::Ship(ShipId(5)), "ship::5"),
        (Source::Ship(ShipId(6)), "ship::unknown"),
    ];
    for (source, target) in cases {
        let output = capture(|| Ping.log(context(source)));
        let expected = format!(r#""target":"{target}""#);
        assert!(output.contains(&expected), "missing {expected} in {output}");
    }
}

#[test]
fn omits_missing_values() {
    let ctx = LogContext {
        round: None,
        ship: None,
        ..context(Source::Admiralty)
    };
    let output = capture(|| Ping.log(ctx));

    for absent in [r#""round""#, r#""ship""#, r#""details""#] {
        assert!(!output.contains(absent), "unexpected {absent} in {output}");
    }
}

/// A message with extra data and a value that must stay hidden.
struct SetMode;

impl std::fmt::Debug for SetMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SetMode { mode: <redacted> }")
    }
}

impl Loggable for SetMode {
    fn kind(&self) -> &'static str {
        "SetMode"
    }

    fn details(&self) -> Option<String> {
        Some("from=cartographer".to_string())
    }
}

#[test]
fn writes_details_and_the_custom_debug() {
    let output = capture(|| SetMode.log(context(Source::Cartographer)));

    for expected in [
        r#""details":"from=cartographer""#,
        r#""msg":"SetMode { mode: <redacted> }""#,
    ] {
        assert!(output.contains(expected), "missing {expected} in {output}");
    }
}
