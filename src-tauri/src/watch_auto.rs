//! Runs automatic topic monitors in the background while the app is open: every half
//! hour the open project's due watches run, and new papers raise a system notification
//! and an event the window uses to reload. Only the open project is checked.

use crate::commands::watch::run;
use crate::db::watches;
use crate::AppState;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

const FIRST_CHECK: Duration = Duration::from_secs(90);
const EVERY: Duration = Duration::from_secs(30 * 60);
/// Event the frontend listens to; the payload is the number of new documents.
pub const EVENT: &str = "watch-new";

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            check(&app).await;
            tokio::time::sleep(EVERY).await;
        }
    });
}

async fn check(app: &AppHandle) {
    let state = app.state::<AppState>();
    let due = match state.db.lock() {
        Ok(conn) => watches::due(&conn).unwrap_or_default(),
        Err(_) => return,
    };
    let mut added = 0;
    for id in due {
        match run(state.inner(), id).await {
            Ok(r) => added += r.added,
            // Offline or rate limited: the watch stays due and is tried at the next check.
            Err(e) => eprintln!("[watch] automatic run {id} failed: {e}"),
        }
    }
    if added == 0 {
        return;
    }
    let _ = app.emit(EVENT, added);
    let body = crate::tr!(format!("{added} paper baru ditemukan oleh pantauan topik."), format!("Topic monitors found {added} new papers."));
    let _ = app.notification().builder().title("Celah").body(body).show();
}
