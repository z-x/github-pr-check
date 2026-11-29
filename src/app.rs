//! Application state and the background refresh worker.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{DateTime, Local};

use crate::github::{Client, FetchError, PullRequest, Snapshot};

/// Gateway errors (502/503/504) in a row after which auto-refresh stops until the user presses `r`.
pub const MAX_GATEWAY_FAILURES: u32 = 3;

pub enum Msg {
    Loading,
    /// The fetch result, and how many fetches in a row have now failed with a gateway error.
    Loaded(Result<Snapshot, FetchError>, u32),
}

/// Fetches immediately, then again every `interval` or whenever something is sent on `refresh_rx`.
/// After `MAX_GATEWAY_FAILURES` gateway errors in a row it waits for a manual refresh only.
/// Exits when the UI drops its end of either channel.
pub fn spawn_worker(mut client: Client, interval: Duration, refresh_rx: Receiver<()>, tx: Sender<Msg>) {
    thread::spawn(move || {
        let mut gateway_failures = 0;
        loop {
            if tx.send(Msg::Loading).is_err() {
                return;
            }
            let result = client.fetch();
            gateway_failures = if matches!(result, Err(FetchError::Gateway(_))) { gateway_failures + 1 } else { 0 };
            let gave_up = gateway_failures >= MAX_GATEWAY_FAILURES;
            if tx.send(Msg::Loaded(result, gateway_failures)).is_err() {
                return;
            }
            let wait = if gave_up {
                refresh_rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                refresh_rx.recv_timeout(interval)
            };
            match wait {
                Ok(()) | Err(RecvTimeoutError::Timeout) => while refresh_rx.try_recv().is_ok() {},
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if gave_up {
                // A manual refresh starts a fresh round of attempts.
                gateway_failures = 0;
            }
        }
    });
}

pub struct App {
    pub login: Option<String>,
    pub prs: Vec<PullRequest>,
    pub selected: usize,
    pub show_details: bool,
    pub loading: bool,
    pub loaded_once: bool,
    pub error: Option<String>,
    /// Gateway errors in a row; retried quietly until `MAX_GATEWAY_FAILURES`.
    pub gateway_failures: u32,
    pub warnings: Vec<String>,
    pub last_update: Option<DateTime<Local>>,
    pub next_refresh: Instant,
    pub interval: Duration,
    pub started: Instant,
}

impl App {
    pub fn new(interval: Duration) -> Self {
        Self {
            login: None,
            prs: Vec::new(),
            selected: 0,
            show_details: true,
            loading: true,
            loaded_once: false,
            error: None,
            gateway_failures: 0,
            warnings: Vec::new(),
            last_update: None,
            next_refresh: Instant::now() + interval,
            interval,
            started: Instant::now(),
        }
    }

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Loading => self.loading = true,
            Msg::Loaded(result, gateway_failures) => {
                self.loading = false;
                self.gateway_failures = gateway_failures;
                self.next_refresh = Instant::now() + self.interval;
                match result {
                    Ok(snap) => {
                        // Keep the same PR selected across refreshes.
                        let selected_url = self.selected_pr().map(|p| p.url.clone());
                        self.prs = snap.prs;
                        self.selected = selected_url
                            .and_then(|url| self.prs.iter().position(|p| p.url == url))
                            .unwrap_or(self.selected)
                            .min(self.prs.len().saturating_sub(1));
                        self.login = Some(snap.login);
                        self.warnings = snap.warnings;
                        self.last_update = Some(snap.fetched_at);
                        self.loaded_once = true;
                        self.error = None;
                    }
                    // Gateway errors are retried quietly; the footer shows only an icon.
                    Err(FetchError::Gateway(_)) => self.error = None,
                    // Keep showing the last good data alongside the error.
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
        }
    }

    pub fn gave_up(&self) -> bool {
        self.gateway_failures >= MAX_GATEWAY_FAILURES
    }

    pub fn selected_pr(&self) -> Option<&PullRequest> {
        self.prs.get(self.selected)
    }

    pub fn select_next(&mut self) {
        if self.selected + 1 < self.prs.len() {
            self.selected += 1;
        }
    }

    pub fn select_prev(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn select_first(&mut self) {
        self.selected = 0;
    }

    pub fn select_last(&mut self) {
        self.selected = self.prs.len().saturating_sub(1);
    }
}
