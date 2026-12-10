//! Make sure a kanata child never outlives the app, even if the app crashes
//! or is killed. A leftover kanata would keep the keyboard grabbed and the TCP
//! port bound, so the next start would fail in confusing ways.
//!
//! Linux uses `PR_SET_PDEATHSIG`, Windows a job object with
//! `KILL_ON_JOB_CLOSE`. macOS has no equivalent; there the port guard in the
//! supervisor reports a leftover instance instead.

#![allow(unsafe_code)]

use tokio::process::{Child, Command};

/// Call before spawning.
pub fn prepare(cmd: &mut Command) {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: the closure runs in the forked child before `exec` and only
        // calls `prctl` and `getppid`, both async-signal-safe.
        unsafe {
            cmd.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                // The parent may already have died between fork and prctl.
                if libc::getppid() == 1 {
                    return Err(std::io::Error::other("parent exited during spawn"));
                }
                Ok(())
            });
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = cmd;
}

/// Call right after spawning.
pub fn adopt(child: &Child) {
    #[cfg(windows)]
    windows::adopt(child);
    #[cfg(not(windows))]
    let _ = child;
}

#[cfg(windows)]
mod windows {
    use std::sync::OnceLock;

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// One job for the whole app. Its handle is intentionally never closed:
    /// Windows closes it when the app exits, which kills every child in it.
    static JOB: OnceLock<usize> = OnceLock::new();

    fn job() -> Option<HANDLE> {
        let raw = *JOB.get_or_init(|| {
            // SAFETY: plain Win32 calls with valid pointers to local data.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return 0;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    std::ptr::from_ref(&info).cast(),
                    u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                        .unwrap_or(u32::MAX),
                );
                if ok == 0 {
                    return 0;
                }
                job as usize
            }
        });
        (raw != 0).then_some(raw as HANDLE)
    }

    pub fn adopt(child: &tokio::process::Child) {
        let (Some(job), Some(process)) = (job(), child.raw_handle()) else { return };
        // SAFETY: both handles are valid for the duration of the call.
        unsafe {
            AssignProcessToJobObject(job, process as HANDLE);
        }
    }
}
