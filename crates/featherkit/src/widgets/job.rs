//! Background thread helpers that wake CPUI cleanly when work completes.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use cpui::Ui;

/// One-shot background computation using a worker thread + `mpsc` + `cpui::Waker`.
pub struct Job<T> {
    rx: Option<Receiver<T>>,
}

impl<T> Default for Job<T> {
    fn default() -> Self {
        Self { rx: None }
    }
}

impl<T: Send + 'static> Job<T> {
    /// Spawns a background task, discarding any previous in-flight task's result.
    pub fn spawn(&mut self, ui: &Ui<'_>, task: impl FnOnce() -> T + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let waker = ui.waker();
        std::thread::spawn(move || {
            let result = task();
            let _ = tx.send(result);
            waker.wake();
        });
        self.rx = Some(rx);
    }

    /// Cancels listening to the current background task.
    pub fn cancel(&mut self) {
        self.rx = None;
    }

    /// Returns whether a task is currently in flight.
    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    /// Polls for completion without blocking.
    pub fn poll(&mut self) -> Option<T> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(value) => {
                self.rx = None;
                Some(value)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.rx = None;
                None
            }
        }
    }
}

/// Background job that reports incremental progress updates before finishing with `T`.
pub enum JobUpdate<P, T> {
    Progress(P),
    Done(T),
}

/// Background task channel supporting both progress notifications and final output.
pub struct ProgressJob<P, T> {
    rx: Option<Receiver<JobUpdate<P, T>>>,
    latest_progress: Option<P>,
}

impl<P, T> Default for ProgressJob<P, T> {
    fn default() -> Self {
        Self {
            rx: None,
            latest_progress: None,
        }
    }
}

impl<P: Send + 'static, T: Send + 'static> ProgressJob<P, T> {
    /// Spawns a background task that may call `report(progress)` as it runs.
    pub fn spawn(&mut self, ui: &Ui<'_>, task: impl FnOnce(&dyn Fn(P)) -> T + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let waker = ui.waker();
        std::thread::spawn(move || {
            let report = |p: P| {
                let _ = tx.send(JobUpdate::Progress(p));
                waker.wake();
            };
            let result = task(&report);
            let _ = tx.send(JobUpdate::Done(result));
            waker.wake();
        });
        self.rx = Some(rx);
        self.latest_progress = None;
    }

    /// Returns whether a task is still running.
    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    /// Returns the most recent progress value reported by the running task.
    pub fn progress(&self) -> Option<&P> {
        self.latest_progress.as_ref()
    }

    /// Drains progress updates and returns `Some(T)` once the task completes.
    pub fn poll(&mut self) -> Option<T> {
        let rx = self.rx.as_ref()?;
        loop {
            match rx.try_recv() {
                Ok(JobUpdate::Progress(p)) => {
                    self.latest_progress = Some(p);
                }
                Ok(JobUpdate::Done(value)) => {
                    self.rx = None;
                    self.latest_progress = None;
                    return Some(value);
                }
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.latest_progress = None;
                    return None;
                }
            }
        }
    }
}
