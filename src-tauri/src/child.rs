use crate::catalog::{err, Result};
use std::process::{Child, Command};

pub fn spawn(cmd: &mut Command) -> Result<Child> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let child = cmd.spawn().map_err(err)?;
    #[cfg(windows)]
    tie(&child);
    Ok(child)
}
/// If job assignment fails, mpv can outlive Candyplay and block installer updates.
#[cfg(windows)]
fn tie(child: &Child) {
    use std::{
        mem::{size_of, zeroed},
        os::windows::io::AsRawHandle,
        ptr::null,
        sync::OnceLock,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    static JOB: OnceLock<usize> = OnceLock::new();
    // The limit structure accepts zeroed fields. The job handle stays open for the process lifetime.
    unsafe {
        let job = *JOB.get_or_init(|| {
            let job = CreateJobObjectW(null(), null());
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            job as usize
        });
        AssignProcessToJobObject(job as _, child.as_raw_handle());
    }
}
