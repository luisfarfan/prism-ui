//! Process resource sampling. A copy of PRISM's
//! `crates/prism-platform/src/process.rs` (macOS `proc_pid_rusage`
//! RUSAGE_INFO_V4), kept here so this reference does not depend on PRISM.

use std::time::Duration;

/// One reading of the current process' resource counters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProcessSample {
    pub resident_bytes: Option<u64>,
    pub footprint_bytes: Option<u64>,
    pub cpu_time: Option<Duration>,
    pub energy_nj: Option<u64>,
    pub wakeups: Option<u64>,
    pub peak_footprint_bytes: Option<u64>,
}

impl ProcessSample {
    pub fn now() -> Self {
        imp::sample()
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::ProcessSample;
    use std::time::Duration;

    #[allow(deprecated)]
    pub fn sample() -> ProcessSample {
        let mut info = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
        // SAFETY: `proc_pid_rusage` writes a `rusage_info_v4` for flavor
        // RUSAGE_INFO_V4; the buffer is exactly that type.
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

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::ProcessSample;

    pub fn sample() -> ProcessSample {
        ProcessSample::default()
    }
}
