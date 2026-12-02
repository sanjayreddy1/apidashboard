use crate::index::{IndexStats, SparseLineIndex};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Handle that keeps a file-system watcher alive for follow mode.
/// Dropping the handle stops the watcher thread.
pub struct FollowHandle {
    stop_tx: mpsc::Sender<()>,
    _thread: JoinHandle<()>,
}

impl FollowHandle {
    pub fn start<F>(index: Arc<SparseLineIndex>, on_update: F) -> notify::Result<Self>
    where
        F: Fn(IndexStats) + Send + 'static,
    {
        let path = index.path().to_path_buf();
        let (ev_tx, ev_rx) = mpsc::channel::<notify::Result<Event>>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();

        let mut watcher: RecommendedWatcher = notify::recommended_watcher(move |res| {
            let _ = ev_tx.send(res);
        })?;

        let watch_target = path.parent().unwrap_or_else(|| Path::new("."));
        watcher.watch(watch_target, RecursiveMode::NonRecursive)?;

        let handle = thread::spawn(move || {
            let _keep_watcher = watcher;
            loop {
                if stop_rx.try_recv().is_ok() {
                    break;
                }
                match ev_rx.recv_timeout(Duration::from_millis(250)) {
                    Ok(Ok(_)) => {
                        if let Ok(true) = index.refresh() {
                            on_update(index.stats());
                        }
                    }
                    Ok(Err(_)) | Err(mpsc::RecvTimeoutError::Timeout) => {
                        // Also poll lightly in case OS coalesced or missed an event
                        if let Ok(true) = index.refresh() {
                            on_update(index.stats());
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Ok(Self {
            stop_tx,
            _thread: handle,
        })
    }

    pub fn stop(self) {
        let _ = self.stop_tx.send(());
    }
}
