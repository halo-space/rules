use std::sync::{Arc, Barrier};
use std::time::Instant;

use super::{Cache, compiled_entry};

// Keep the same key size and a shared, already compiled plan. The sample
// measures the two actual critical sections, excluding parsing and compilation.
fn measure(capacity: usize, hit_rate: usize, threads: usize, count: usize) {
    let cache = Cache::new(capacity).expect("positive capacity");
    let (hot, plan) = compiled_entry("00000000");
    let key = |id: usize| {
        let mut key = hot.clone();
        key.rule_set_id = format!("{id:08}").into();
        key
    };
    for id in (0..capacity).rev() {
        cache.insert_or_get(key(id), plan.clone());
    }
    let gate = Barrier::new(threads);
    let samples = std::thread::scope(|scope| {
        let work = |worker: usize| {
            let mut samples = Vec::with_capacity(count);
            gate.wait();
            for n in 0..count {
                let hit = n % 10 < hit_rate / 10;
                let request = if hit {
                    hot.clone()
                } else {
                    key(capacity + worker * count + n)
                };
                let start = Instant::now();
                let mut state = cache.lock();
                let mut wait = start.elapsed();
                let found = state.get(&request);
                drop(state);
                if found.is_none() {
                    let retry = Instant::now();
                    let mut state = cache.lock();
                    wait += retry.elapsed();
                    let publication =
                        state.insert(request, Arc::clone(&plan), capacity, cache.max_bytes());
                    drop(state);
                    drop(publication);
                }
                samples.push((start.elapsed().as_nanos(), wait.as_nanos(), found.is_some()));
            }
            samples
        };
        let handles = (0..threads)
            .map(|i| scope.spawn(move || work(i)))
            .collect::<Vec<_>>();
        handles
            .into_iter()
            .flat_map(|t| t.join().expect("worker finished"))
            .collect::<Vec<_>>()
    });
    let mut times = samples.iter().map(|s| s.0).collect::<Vec<_>>();
    times.sort_unstable();
    let size = times.len();
    let hits = samples.iter().filter(|s| s.2).count();
    let mean = times.iter().sum::<u128>() / size as u128;
    let wait = samples.iter().map(|s| s.1).sum::<u128>() / size as u128;
    assert_eq!(cache.len(), capacity);
    assert!(cache.bytes() <= cache.max_bytes());
    assert_eq!(hits, size * hit_rate / 100);
    println!(
        "capacity={capacity} workers={threads} hits={hits}/{size} mean={mean}ns p95={}ns wait={wait}ns",
        times[size * 95 / 100]
    );
}

#[test]
fn contention() {
    let (sizes, count) = if cfg!(debug_assertions) {
        ([8, 32], 20)
    } else {
        ([64, 4096], 2000)
    };
    for capacity in sizes {
        for rate in [100, 90, 0] {
            for threads in [1, 4] {
                measure(capacity, rate, threads, count);
            }
        }
    }
}
