use std::io::Write;
use std::sync::{Arc, Mutex};

use super::report_panic;

#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl Write for Written {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_panic_is_logged_with_its_place_and_without_its_message() {
    // Defect: the message of a panic carries data the service holds into the logs.
    let written = Written::default();
    let writer = written.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .finish();
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(report_panic));
    tracing::subscriber::with_default(subscriber, || {
        let caught = std::panic::catch_unwind(|| {
            std::hint::black_box(Err::<(), &str>("TEXT-OF-THE-PANIC")).unwrap();
        });
        assert!(caught.is_err());
    });
    std::panic::set_hook(before);
    let text = String::from_utf8(written.0.lock().unwrap().clone()).unwrap();
    assert!(!text.contains("TEXT-OF-THE-PANIC"), "{text}");
    assert!(text.contains(r#""message":"panic""#), "{text}");
    assert!(text.contains("tests.rs:"), "{text}");
}
