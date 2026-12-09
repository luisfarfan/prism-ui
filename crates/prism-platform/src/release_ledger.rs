//! Bookkeeping for native resources whose release can fail.
//!
//! Removing a composition surface is fallible (AppKit may refuse while the
//! window is mid-draw, or composition may be unavailable for a moment). A
//! resource must therefore stay **accounted for until it is actually
//! released**: it leaves the ledger only when its release succeeded or the
//! window no longer holds it. A failed release goes back, with its failure
//! counted, and is retried on a bounded backoff; once the bound is reached no
//! timer keeps retrying, but the resource stays in the ledger (so
//! diagnostics still report it) and is attempted again whenever the window
//! flushes next.
//!
//! The ledger is plain data so its rules are unit-tested on every platform;
//! only `composition.rs` (macOS, gpui-fast) connects it to real surfaces.

// Used by the macOS + gpui-fast composition layer; compiled everywhere so its
// tests run on every CI platform.
#![cfg_attr(not(all(target_os = "macos", feature = "gpui-fast")), allow(dead_code))]

use std::time::Duration;

/// Failed attempts after which no timer retries a release any more.
pub(crate) const MAX_RELEASE_ATTEMPTS: u32 = 6;

/// First retry delay; it doubles with each consecutive failure.
const FIRST_RETRY: Duration = Duration::from_millis(50);

/// Delay before the next attempt after `failures` consecutive failures, or
/// `None` once the bound is reached (or nothing has failed).
pub(crate) fn retry_delay(failures: u32) -> Option<Duration> {
    (1..MAX_RELEASE_ATTEMPTS)
        .contains(&failures)
        .then(|| FIRST_RETRY * (1 << (failures - 1)))
}

/// A resource that still has to be released, with how often that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Owed<T> {
    pub item: T,
    pub failures: u32,
}

impl<T> Owed<T> {
    pub(crate) fn new(item: T) -> Self {
        Self { item, failures: 0 }
    }
}

/// Resources owed to a window, counted until they are released.
#[derive(Debug)]
pub(crate) struct ReleaseLedger<T> {
    owed: Vec<Owed<T>>,
}

impl<T> Default for ReleaseLedger<T> {
    fn default() -> Self {
        Self { owed: Vec::new() }
    }
}

impl<T> ReleaseLedger<T> {
    /// Starts accounting for `item`.
    pub(crate) fn owe(&mut self, item: T) {
        self.owed.push(Owed::new(item));
    }

    /// Resources not released yet (what diagnostics report).
    pub(crate) fn len(&self) -> usize {
        self.owed.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.owed.is_empty()
    }

    /// Hands every owed resource out for a release attempt. The caller must
    /// give back what it could not release with [`Self::restore`].
    pub(crate) fn take(&mut self) -> Vec<Owed<T>> {
        std::mem::take(&mut self.owed)
    }

    /// Puts resources whose release failed back, ahead of any owed since.
    pub(crate) fn restore(&mut self, failed: Vec<Owed<T>>) {
        self.owed.splice(0..0, failed);
    }

    /// When a timer should retry: the backoff of the least-retried resource
    /// that has failed, so a resource that keeps failing never starves a
    /// fresh one; `None` when nothing has failed or every one is exhausted.
    pub(crate) fn next_retry(&self) -> Option<Duration> {
        self.owed
            .iter()
            .map(|o| o.failures)
            .filter(|f| *f > 0)
            .min()
            .and_then(retry_delay)
    }
}

/// Tries to release every resource in `owed`. `release` returns whether it is
/// now released (removed, or no longer held by the window). Resources it
/// could not release come back with their failure counted, never dropped.
pub(crate) fn release_all<T>(
    owed: Vec<Owed<T>>,
    mut release: impl FnMut(&T) -> bool,
) -> Vec<Owed<T>> {
    owed.into_iter()
        .filter_map(|o| {
            if release(&o.item) {
                None
            } else {
                Some(Owed {
                    failures: o.failures.saturating_add(1),
                    ..o
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake window: `held` surfaces it still has; `broken` ones refuse to
    /// be removed until `heal` is called.
    #[derive(Default)]
    struct Window {
        held: Vec<u32>,
        broken: Vec<u32>,
        attempts: u32,
    }

    impl Window {
        fn remove(&mut self, id: &u32) -> bool {
            self.attempts += 1;
            if self.broken.contains(id) {
                return false;
            }
            self.held.retain(|h| h != id);
            true
        }
    }

    /// The flush protocol of `composition.rs`: take, attempt, restore.
    fn flush(ledger: &mut ReleaseLedger<u32>, window: &mut Window) -> Option<Duration> {
        let failed = release_all(ledger.take(), |id| window.remove(id));
        ledger.restore(failed);
        ledger.next_retry()
    }

    #[test]
    fn a_successful_release_leaves_the_ledger() {
        let mut window = Window {
            held: vec![1, 2],
            ..Window::default()
        };
        let mut ledger = ReleaseLedger::default();
        ledger.owe(1);
        ledger.owe(2);
        assert_eq!(ledger.len(), 2);
        assert_eq!(flush(&mut ledger, &mut window), None);
        assert!(ledger.is_empty());
        assert!(window.held.is_empty());
    }

    #[test]
    fn a_failed_release_stays_accounted_until_it_succeeds() {
        let mut window = Window {
            held: vec![1, 2],
            broken: vec![2],
            ..Window::default()
        };
        let mut ledger = ReleaseLedger::default();
        ledger.owe(1);
        ledger.owe(2);

        assert!(flush(&mut ledger, &mut window).is_some(), "a retry is due");
        assert_eq!(ledger.len(), 1, "only the unreleased surface stays counted");
        assert_eq!(window.held, vec![2], "and it really is still in the window");

        // Still failing: still counted, never silently forgotten.
        flush(&mut ledger, &mut window);
        assert_eq!(ledger.len(), 1);

        window.broken.clear();
        assert_eq!(flush(&mut ledger, &mut window), None);
        assert!(ledger.is_empty(), "counted until effectively released");
        assert!(window.held.is_empty());
    }

    #[test]
    fn retries_are_bounded_and_back_off() {
        let mut window = Window {
            held: vec![7],
            broken: vec![7],
            ..Window::default()
        };
        let mut ledger = ReleaseLedger::default();
        ledger.owe(7);

        let mut delays = Vec::new();
        while let Some(delay) = flush(&mut ledger, &mut window) {
            delays.push(delay);
            assert!(delays.len() < 100, "the retry chain must end");
        }
        assert_eq!(delays.len() as u32, MAX_RELEASE_ATTEMPTS - 1);
        assert_eq!(window.attempts, MAX_RELEASE_ATTEMPTS);
        assert!(delays.windows(2).all(|w| w[1] == w[0] * 2), "{delays:?}");
        assert_eq!(delays[0], FIRST_RETRY);

        // Exhausted: no timer retries, but it is still reported...
        assert_eq!(ledger.len(), 1);
        assert_eq!(ledger.next_retry(), None);
    }

    #[test]
    fn an_exhausted_resource_is_released_by_the_next_flush() {
        let mut window = Window {
            held: vec![7],
            broken: vec![7],
            ..Window::default()
        };
        let mut ledger = ReleaseLedger::default();
        ledger.owe(7);
        while flush(&mut ledger, &mut window).is_some() {}
        assert_eq!(ledger.len(), 1);

        // ...and a later flush (any drop or layer change schedules one) frees
        // it once the window cooperates again.
        window.broken.clear();
        flush(&mut ledger, &mut window);
        assert!(ledger.is_empty());
        assert!(window.held.is_empty());
    }

    #[test]
    fn a_fresh_resource_is_not_starved_by_one_that_keeps_failing() {
        let mut window = Window {
            held: vec![1],
            broken: vec![1],
            ..Window::default()
        };
        let mut ledger = ReleaseLedger::default();
        ledger.owe(1);
        while flush(&mut ledger, &mut window).is_some() {}

        window.held.push(2);
        window.broken.push(2);
        ledger.owe(2);
        // 1 is exhausted, 2 has failed once: the timer follows 2.
        assert_eq!(flush(&mut ledger, &mut window), Some(FIRST_RETRY));
        assert_eq!(ledger.len(), 2);
    }

    #[test]
    fn resources_owed_while_a_release_runs_are_kept() {
        let mut ledger = ReleaseLedger::default();
        ledger.owe(1);
        let taken = ledger.take();
        assert_eq!(ledger.len(), 0, "taken out for the attempt");
        ledger.owe(2); // a material dropped meanwhile
        ledger.restore(release_all(taken, |_| false));
        assert_eq!(ledger.len(), 2, "neither is lost");
        let order: Vec<u32> = ledger.take().iter().map(|o| o.item).collect();
        assert_eq!(order, vec![1, 2], "oldest first");
    }

    #[test]
    fn release_all_counts_failures_and_keeps_the_resource() {
        let owed = vec![
            Owed::new(1u32),
            Owed {
                item: 2,
                failures: 3,
            },
        ];
        let failed = release_all(owed, |id| *id == 1);
        assert_eq!(
            failed,
            vec![Owed {
                item: 2,
                failures: 4
            }]
        );
    }

    #[test]
    fn failure_counts_saturate() {
        let failed = release_all(
            vec![Owed {
                item: 1u32,
                failures: u32::MAX,
            }],
            |_| false,
        );
        assert_eq!(failed[0].failures, u32::MAX);
    }

    #[test]
    fn retry_delay_is_bounded() {
        assert_eq!(retry_delay(0), None);
        assert_eq!(retry_delay(1), Some(Duration::from_millis(50)));
        assert_eq!(retry_delay(5), Some(Duration::from_millis(800)));
        assert_eq!(retry_delay(MAX_RELEASE_ATTEMPTS), None);
        assert_eq!(retry_delay(u32::MAX), None);
    }
}
