//! Process resource sampling for benchmarks and diagnostics.
//!
//! Reads the current process' memory, CPU time and (on macOS) the energy
//! the kernel billed to it. Everything is read from public, documented OS
//! interfaces: `proc_pid_rusage` on macOS, `/proc/self` on Linux. Fields a
//! platform cannot report are `None`; nothing is estimated.

use std::time::Duration;

/// One reading of the current process' resource counters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProcessSample {
    /// Resident set size in bytes.
    pub resident_bytes: Option<u64>,
    /// Physical footprint in bytes (macOS: what Activity Monitor calls
    /// "Memory"; includes compressed and GPU-shared pages).
    pub footprint_bytes: Option<u64>,
    /// User plus system CPU time consumed so far.
    pub cpu_time: Option<Duration>,
    /// Energy billed to the process so far, in nanojoules (macOS only).
    pub energy_nj: Option<u64>,
    /// Wakeups so far (package-idle plus interrupt wakeups, macOS only): how
    /// often the process woke the CPU. An idle app should add almost none.
    pub wakeups: Option<u64>,
    /// Highest physical footprint the process reached, in bytes (macOS).
    pub peak_footprint_bytes: Option<u64>,
}

/// Machine conditions that change performance results: a benchmark taken
/// in Low Power Mode or under thermal pressure is not comparable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SystemConditions {
    /// Low Power Mode is on (macOS).
    pub low_power: Option<bool>,
    /// `NSProcessInfo.thermalState`: 0 nominal, 1 fair, 2 serious, 3 critical.
    pub thermal_state: Option<u8>,
}

impl SystemConditions {
    /// Reads the current conditions (all `None` off macOS).
    pub fn now() -> Self {
        #[cfg(target_os = "macos")]
        {
            let info = objc2_foundation::NSProcessInfo::processInfo();
            Self {
                low_power: Some(info.isLowPowerModeEnabled()),
                thermal_state: Some(info.thermalState().0.clamp(0, 3) as u8),
            }
        }
        #[cfg(not(target_os = "macos"))]
        Self::default()
    }
}

impl ProcessSample {
    /// Samples the current process.
    pub fn now() -> Self {
        imp::sample()
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::ProcessSample;
    use std::time::Duration;

    // libc deprecates the Mach timebase items in favour of `mach2`; they
    // are still the documented Mach interface.
    #[allow(deprecated)]
    pub fn sample() -> ProcessSample {
        let mut info = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
        // SAFETY: `proc_pid_rusage` writes a `rusage_info_v4` into the
        // buffer for flavor RUSAGE_INFO_V4; the buffer is exactly that type
        // and lives for the duration of the call.
        let rc = unsafe {
            libc::proc_pid_rusage(
                libc::getpid(),
                libc::RUSAGE_INFO_V4,
                info.as_mut_ptr().cast::<libc::rusage_info_t>(),
            )
        };
        if rc != 0 {
            return ProcessSample::default();
        }
        // SAFETY: the call succeeded, so the kernel initialised the struct.
        let info = unsafe { info.assume_init() };
        // ri_user_time / ri_system_time are in Mach absolute time units.
        let mut tb = libc::mach_timebase_info { numer: 0, denom: 0 };
        // SAFETY: `mach_timebase_info` fills the struct passed by pointer.
        let ok = unsafe { libc::mach_timebase_info(&mut tb) } == 0 && tb.denom != 0;
        let cpu = ok.then(|| {
            let ticks = info.ri_user_time as u128 + info.ri_system_time as u128;
            Duration::from_nanos((ticks * tb.numer as u128 / tb.denom as u128) as u64)
        });
        ProcessSample {
            resident_bytes: Some(info.ri_resident_size),
            footprint_bytes: Some(info.ri_phys_footprint),
            cpu_time: cpu,
            energy_nj: Some(info.ri_billed_energy),
            wakeups: Some(info.ri_pkg_idle_wkups + info.ri_interrupt_wkups),
            peak_footprint_bytes: Some(info.ri_lifetime_max_phys_footprint),
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::ProcessSample;
    use std::time::Duration;

    pub fn sample() -> ProcessSample {
        // SAFETY: sysconf has no preconditions.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
        // SAFETY: as above.
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
        let resident = std::fs::read_to_string("/proc/self/statm")
            .ok()
            .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
            .map(|pages| pages * page);
        let cpu = std::fs::read_to_string("/proc/self/stat")
            .ok()
            .and_then(|s| {
                // Fields after the parenthesised command name; utime/stime are
                // the 14th and 15th fields of the whole line.
                let rest = s.get(s.rfind(')')? + 2..)?;
                let f: Vec<&str> = rest.split_whitespace().collect();
                let ticks = f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?;
                Some(Duration::from_nanos(ticks * 1_000_000_000 / hz))
            });
        ProcessSample {
            resident_bytes: resident,
            footprint_bytes: None,
            cpu_time: cpu,
            energy_nj: None,
            wakeups: None,
            peak_footprint_bytes: None,
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
mod imp {
    use super::ProcessSample;

    pub fn sample() -> ProcessSample {
        ProcessSample::default()
    }
}

// Sampling is implemented on macOS and Linux only; elsewhere it returns the
// default, so there is nothing to test.
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests {
    use super::*;

    #[test]
    fn samples_are_monotonic() {
        let a = ProcessSample::now();
        let mut x = 0u64;
        for i in 0..5_000_000u64 {
            x = x.wrapping_add(i * i);
        }
        std::hint::black_box(x);
        let b = ProcessSample::now();
        assert!(a.resident_bytes.unwrap() > 0);
        assert!(b.cpu_time.unwrap() >= a.cpu_time.unwrap());
    }
}
