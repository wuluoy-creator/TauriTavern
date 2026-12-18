//! Callgrind and kernel I/O counters for the replay process, alongside allocation requests.

use std::collections::BTreeMap;

use super::allocator;

pub type Counters = BTreeMap<&'static str, u64>;

/// The counters at one moment, and what reading them added to them.
pub struct Snapshot {
    counters: Counters,
    cost: Counters,
}

/// Callgrind runs with `--dump-before=tt_perf_step_boundary`, so each call closes one dump.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn tt_perf_step_boundary() {
    std::hint::black_box(());
}

/// The counters now. The allocations come first, so building the snapshot counts the same in every step.
pub fn snapshot() -> Result<Snapshot, String> {
    let requests = allocator::requests();
    let mut snapshot = system()?;
    snapshot.counters.extend(requests);
    Ok(snapshot)
}

fn system() -> Result<Snapshot, String> {
    use std::io::Read;
    // The kernel renders the values before it counts the read that returns them; one read keeps that cost exact.
    let mut text = [0u8; 512];
    let length = std::fs::File::open("/proc/self/io")
        .and_then(|mut file| file.read(&mut text))
        .map_err(|error| format!("/proc/self/io: {error}"))?;
    if length == text.len() {
        return Err("/proc/self/io does not fit one read".to_string());
    }
    let io =
        std::str::from_utf8(&text[..length]).map_err(|error| format!("/proc/self/io: {error}"))?;
    let field = |name: &str| {
        io.lines()
            .find_map(|line| {
                line.strip_prefix(name)?
                    .strip_prefix(": ")?
                    .trim()
                    .parse::<u64>()
                    .ok()
            })
            .ok_or_else(|| format!("/proc/self/io has no {name}"))
    };
    Ok(Snapshot {
        counters: Counters::from([
            ("readBytes", field("rchar")?),
            ("readOps", field("syscr")?),
            ("writeBytes", field("wchar")?),
            ("writeOps", field("syscw")?),
        ]),
        cost: Counters::from([("readBytes", length as u64), ("readOps", 1)]),
    })
}

/// The work since `start`, excluding the reading of `start` itself.
pub fn since(start: &Snapshot) -> Result<Counters, String> {
    let end = snapshot()?;
    Ok(end
        .counters
        .iter()
        .map(|(name, value)| {
            let cost = start.cost.get(name).copied().unwrap_or(0);
            (*name, value - start.counters[name] - cost)
        })
        .collect())
}
