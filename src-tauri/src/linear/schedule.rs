//! When to ask Linear again. Pure, so the rate-limit guards are unit-tested:
//! one request per project per interval (however many widgets show it), exponential
//! backoff after failures, the server's `Retry-After` when rate limited, and a minimum
//! spacing for manual refreshes.

use std::collections::BTreeSet;

/// A manual refresh is ignored if the project was asked less than this long ago.
pub const MANUAL_MIN_SPACING_MS: u64 = 30_000;
/// First backoff after a failure; doubles each time, capped.
pub const BACKOFF_START_MS: u64 = 60_000;
pub const BACKOFF_MAX_MS: u64 = 30 * 60_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProjectSchedule {
    pub last_success: Option<u64>,
    pub last_attempt: Option<u64>,
    pub failures: u32,
    pub retry_at: Option<u64>,
}

impl ProjectSchedule {
    /// Due for an automatic refresh at `now` (ms) with the configured interval.
    pub fn is_due(&self, now: u64, interval_ms: u64) -> bool {
        if self.retry_at.is_some_and(|at| now < at) {
            return false;
        }
        if self.failures > 0 {
            return true; // the backoff delay has passed
        }
        self.last_success
            .is_none_or(|t| now.saturating_sub(t) >= interval_ms)
    }

    /// Whether a manual refresh may go ahead now.
    pub fn allows_manual(&self, now: u64) -> bool {
        self.retry_at.is_none_or(|at| now >= at)
            && self
                .last_attempt
                .is_none_or(|t| now.saturating_sub(t) >= MANUAL_MIN_SPACING_MS)
    }

    pub fn succeeded(&mut self, now: u64) {
        *self = Self {
            last_success: Some(now),
            last_attempt: Some(now),
            failures: 0,
            retry_at: None,
        };
    }

    /// Records a failure; `retry_after_s` is the server's `Retry-After`, if any.
    pub fn failed(&mut self, now: u64, retry_after_s: Option<u64>) {
        self.failures += 1;
        self.last_attempt = Some(now);
        let exponential = BACKOFF_START_MS
            .saturating_mul(1 << (self.failures - 1).min(16))
            .min(BACKOFF_MAX_MS);
        let delay = retry_after_s.map_or(exponential, |s| s.saturating_mul(1000).max(1000));
        self.retry_at = Some(now + delay);
    }
}

/// Distinct project ids among the widgets, so each project is fetched once.
pub fn projects_to_track<'a>(ids: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    ids.into_iter()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEN_MIN: u64 = 10 * 60_000;

    #[test]
    fn a_never_fetched_project_is_due() {
        assert!(ProjectSchedule::default().is_due(0, TEN_MIN));
    }

    #[test]
    fn a_fresh_project_waits_for_the_interval() {
        let mut s = ProjectSchedule::default();
        s.succeeded(1_000);
        assert!(!s.is_due(1_000 + TEN_MIN - 1, TEN_MIN));
        assert!(s.is_due(1_000 + TEN_MIN, TEN_MIN));
    }

    #[test]
    fn failures_back_off_exponentially_up_to_a_cap() {
        let mut s = ProjectSchedule::default();
        let mut delays = vec![];
        for _ in 0..8 {
            s.failed(0, None);
            delays.push(s.retry_at.unwrap());
        }
        assert_eq!(&delays[..4], [60_000, 120_000, 240_000, 480_000]);
        assert_eq!(*delays.last().unwrap(), BACKOFF_MAX_MS);
        assert!(!s.is_due(BACKOFF_MAX_MS - 1, TEN_MIN));
        assert!(s.is_due(BACKOFF_MAX_MS, TEN_MIN));
    }

    #[test]
    fn rate_limits_wait_for_retry_after() {
        let mut s = ProjectSchedule::default();
        s.failed(5_000, Some(90));
        assert_eq!(s.retry_at, Some(95_000));
        assert!(!s.allows_manual(94_999));
    }

    #[test]
    fn success_resets_the_backoff() {
        let mut s = ProjectSchedule::default();
        s.failed(0, None);
        s.failed(0, None);
        s.succeeded(10);
        assert_eq!((s.failures, s.retry_at), (0, None));
    }

    #[test]
    fn manual_refreshes_are_spaced() {
        let mut s = ProjectSchedule::default();
        assert!(s.allows_manual(0));
        s.succeeded(0);
        assert!(!s.allows_manual(MANUAL_MIN_SPACING_MS - 1));
        assert!(s.allows_manual(MANUAL_MIN_SPACING_MS));
    }

    #[test]
    fn widgets_on_the_same_project_share_one_request() {
        let tracked = projects_to_track(["p1", "p2", "p1", " ", "p2 "]);
        assert_eq!(tracked.into_iter().collect::<Vec<_>>(), ["p1", "p2"]);
    }
}
