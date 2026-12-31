use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

const MAX_FAILURES: u32 = 20;
const WINDOW: Duration = Duration::from_secs(60);

/// 接続元ごとにログインの失敗を数え、続いたら一時的に止める。
///
/// パスワードは約79ビットの乱数なので総当たりでは当たらない。学内の多くの人が同じ
/// アドレスに見えることもあるため、上限は打ち間違いでは届かない回数にする。
#[derive(Default)]
pub struct LoginLimiter(Mutex<HashMap<IpAddr, Failures>>);

struct Failures {
    count: u32,
    since: Instant,
}

impl LoginLimiter {
    /// 止めている間は、次に試せるまでの時間を返す。
    pub fn blocked_for(&self, ip: IpAddr, now: Instant) -> Option<Duration> {
        let mut failures = self.lock();
        failures.retain(|_, f| now.duration_since(f.since) < WINDOW);
        failures
            .get(&ip)
            .filter(|f| f.count >= MAX_FAILURES)
            .map(|f| WINDOW.saturating_sub(now.duration_since(f.since)))
    }

    pub fn record_failure(&self, ip: IpAddr, now: Instant) {
        self.lock()
            .entry(ip)
            .or_insert(Failures {
                count: 0,
                since: now,
            })
            .count += 1;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<IpAddr, Failures>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_only_the_failing_address_until_the_window_ends() {
        let limiter = LoginLimiter::default();
        let (a, b) = ([10, 0, 0, 1].into(), [10, 0, 0, 2].into());
        let start = Instant::now();
        for _ in 0..MAX_FAILURES - 1 {
            limiter.record_failure(a, start);
        }
        assert_eq!(limiter.blocked_for(a, start), None);

        limiter.record_failure(a, start);
        assert_eq!(limiter.blocked_for(a, start), Some(WINDOW));
        assert_eq!(limiter.blocked_for(b, start), None);
        assert_eq!(limiter.blocked_for(a, start + WINDOW), None);
    }
}
