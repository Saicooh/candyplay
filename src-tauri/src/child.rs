use crate::catalog::{err, Result};
use std::{
    ops::{Deref, DerefMut},
    process::{Child, Command},
};

fn start(cmd: &mut Command) -> Result<Child> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    // Windows looks for programs in the current folder before PATH, and that folder can be a download.
    cmd.env("NoDefaultCurrentDirectoryInExePath", "1");
    cmd.spawn().map_err(err)
}

pub fn spawn(cmd: &mut Command) -> Result<Child> {
    let child = start(cmd)?;
    // If job assignment fails, mpv can outlive Candyplay and block installer updates.
    #[cfg(windows)]
    {
        static JOB: std::sync::OnceLock<Option<job::Job>> = std::sync::OnceLock::new();
        if let Some(job) = JOB.get_or_init(|| job::Job::new(false)) {
            job.add(&child);
        }
    }
    Ok(child)
}

/// Decodes a library file in the background. It cannot start programs, and dropping it ends the process.
pub struct Worker {
    child: Child,
    #[cfg(windows)]
    _job: Option<job::Job>,
}
impl Worker {
    pub fn spawn(cmd: &mut Command) -> Result<Self> {
        let child = start(cmd)?;
        #[cfg(windows)]
        let job = job::Job::new(true).filter(|job| job.add(&child));
        Ok(Self {
            child,
            #[cfg(windows)]
            _job: job,
        })
    }
}
impl Deref for Worker {
    type Target = Child;
    fn deref(&self) -> &Child {
        &self.child
    }
}
impl DerefMut for Worker {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.child
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(windows)]
mod job {
    use std::{
        mem::{size_of, zeroed},
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::Child,
        ptr::null,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_JOB_MEMORY,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// Enough to decode 8K video with one frame thread per core.
    const MEMORY: usize = 4 << 30;

    /// Closing the handle ends the processes in the job.
    pub struct Job(OwnedHandle);
    impl Job {
        pub fn new(alone: bool) -> Option<Self> {
            // The limit structure accepts zeroed fields and outlives the call that reads it.
            unsafe {
                let handle = CreateJobObjectW(null(), null());
                if handle.is_null() {
                    return None;
                }
                let job = Self(OwnedHandle::from_raw_handle(handle));
                let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                if alone {
                    limits.BasicLimitInformation.LimitFlags |=
                        JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_JOB_MEMORY;
                    limits.BasicLimitInformation.ActiveProcessLimit = 1;
                    limits.JobMemoryLimit = MEMORY;
                }
                let set = SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                (set != 0).then_some(job)
            }
        }
        pub fn add(&self, child: &Child) -> bool {
            // Both handles stay open during the call.
            unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) != 0 }
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_worker_cannot_start_programs_or_outlive_its_owner() {
        let run = |script: &str| {
            let mut cmd = Command::new("cmd.exe");
            cmd.args(["/d", "/c", script]);
            cmd
        };
        // hostname.exe is a separate program, unlike the commands built into cmd.
        let started = |code: Option<i32>| code == Some(0);
        assert!(started(
            start(&mut run("hostname.exe >nul 2>nul"))
                .unwrap()
                .wait()
                .unwrap()
                .code()
        ));
        let mut worker = Worker::spawn(&mut run(
            // Wait for the job assignment before trying to start the program.
            "(for /l %i in (1,1,200000) do @rem) & hostname.exe >nul 2>nul",
        ))
        .unwrap();
        assert!(!started(worker.wait().unwrap().code()));

        let worker = Worker::spawn(&mut run("for /l %i in (0,0,1) do @rem")).unwrap();
        let id = worker.id();
        drop(worker);
        assert!(!running(id));
    }

    fn running(id: u32) -> bool {
        use windows_sys::Win32::{
            Foundation::{CloseHandle, WAIT_TIMEOUT},
            System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
        };
        unsafe {
            let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, id);
            if handle.is_null() {
                return false;
            }
            let state = WaitForSingleObject(handle, 0);
            CloseHandle(handle);
            state == WAIT_TIMEOUT
        }
    }
}
