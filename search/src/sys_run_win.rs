//! sys_run.rs on Windows: the part of it the rest of fewer uses. Windows has no
//! pseudo-terminals here, no sessions and no signals: `run` reads pipes there (run.rs), and a
//! background process is started in a process group of its own, with no window. What a process
//! group is on Mac and Linux, a job object is here (Group): read-ahead starts its jobs in one, so
//! that stopping a job at its time stops every program it started (ahead.rs).

use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};

pub const SIGKILL: i32 = 9;

/// Start `c` away from this program's console: in a process group of its own (Ctrl-C there
/// does not reach it) and with a hidden console of its own (closing the window does not end
/// it, and the programs it starts open no window).
pub fn detach(c: &mut Command) {
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
}

/// Windows has no signals: false, nothing sent (a program is ended with Child::kill, and with
/// what it started by its Group).
pub fn send_signal(_pid: i32, _sig: i32) -> bool {
    false
}

/// `run` never gives a command a pseudo-terminal on Windows: as if stdout were no terminal.
pub fn is_tty(_fd: i32) -> bool {
    false
}

/// Ctrl-C and Ctrl-Break reach the command, which shares the console, and not `run`: it goes
/// on reading the command's output and records its end.
pub fn leave_ctrl_c_to_the_command() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    // CTRL_C_EVENT (0) and CTRL_BREAK_EVENT (1) are taken; closing the window, logging off
    // and shutting down are not
    unsafe extern "system" fn taken(kind: u32) -> i32 {
        (kind <= 1) as i32
    }
    // SAFETY: adds a handler that only returns a number
    unsafe {
        SetConsoleCtrlHandler(Some(taken), 1);
    }
}

// (handles as isize, as sys.rs declares the same calls)
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: *const std::ffi::c_void, name: *const u16) -> isize;
    fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
    fn TerminateJobObject(job: isize, exit_code: u32) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Thread32First(snapshot: isize, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: isize, entry: *mut ThreadEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, thread_id: u32) -> isize;
    fn ResumeThread(thread: isize) -> u32;
}

/// Windows' THREADENTRY32: a thread in a snapshot of the system's threads, and its process.
#[repr(C)]
#[allow(dead_code)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    thread_id: u32,
    process_id: u32,
    base_priority: i32,
    delta_priority: i32,
    flags: u32,
}

/// A process group, Windows' way: a job object. The process started in it (spawn_in_group) and
/// every process it starts after are in it (none may leave it), so `stop` ends them all at once,
/// where Child::kill ends only the one. Dropped, it is closed and leaves them running, as a
/// process group on Mac and Linux does.
pub struct Group(isize);

impl Group {
    /// End every process in the group now (their exit code 1).
    pub fn stop(&self) -> bool {
        // SAFETY: the job's handle, open while the Group is
        unsafe { TerminateJobObject(self.0, 1) != 0 }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        // SAFETY: the job's handle, ours, closed once
        unsafe {
            CloseHandle(self.0);
        }
    }
}

/// Start `c` in a Group of its own: started suspended, put into a new job object, then let run,
/// so that nothing it starts is outside the job. None for the Group when Windows gave no job or
/// would not put the process in it: then it runs as `c.spawn()` starts it, and Child::kill ends
/// it alone, as before. `c`'s creation flags are replaced (no command started this way sets any).
pub fn spawn_in_group(c: &mut Command) -> io::Result<(Child, Option<Group>)> {
    const CREATE_SUSPENDED: u32 = 0x0000_0004;
    // SAFETY: a new job object, with no name and no security attributes (its handle is not
    // passed on to the programs started)
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job == 0 {
        return Ok((c.spawn()?, None));
    }
    let group = Group(job);
    c.creation_flags(CREATE_SUSPENDED);
    let started = c.spawn();
    c.creation_flags(0);
    let mut child = started?;
    // SAFETY: the job's handle and the child's, both open
    let held = unsafe { AssignProcessToJobObject(group.0, child.as_raw_handle() as isize) } != 0;
    if !resume(child.id()) {
        // (it would never run: ended, and started again as before, without a group)
        let _ = child.kill();
        let _ = child.wait();
        return Ok((c.spawn()?, None));
    }
    Ok((child, held.then_some(group)))
}

/// Let a process started suspended run: each thread of it resumed once (a process just started
/// suspended has one, its first). Whether one was.
fn resume(pid: u32) -> bool {
    const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;
    const THREAD_SUSPEND_RESUME: u32 = 0x0002;
    // SAFETY: a snapshot of the system's threads, closed below
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    // (INVALID_HANDLE_VALUE)
    if snap == -1 || snap == 0 {
        return false;
    }
    let mut e = ThreadEntry { size: std::mem::size_of::<ThreadEntry>() as u32, usage: 0, thread_id: 0, process_id: 0, base_priority: 0, delta_priority: 0, flags: 0 };
    let mut resumed = false;
    // SAFETY: `e` is a THREADENTRY32 with its size set, as both calls want it
    let mut more = unsafe { Thread32First(snap, &mut e) } != 0;
    while more {
        if e.process_id == pid {
            // SAFETY: a thread of the process just started, its handle closed once used
            unsafe {
                let t = OpenThread(THREAD_SUSPEND_RESUME, 0, e.thread_id);
                if t != 0 {
                    resumed |= ResumeThread(t) != u32::MAX;
                    CloseHandle(t);
                }
            }
        }
        // SAFETY: as Thread32First
        more = unsafe { Thread32Next(snap, &mut e) } != 0;
    }
    // SAFETY: the snapshot's handle, closed once
    unsafe {
        CloseHandle(snap);
    }
    resumed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::process::Stdio;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn WaitForSingleObject(h: isize, ms: u32) -> u32;
        fn TerminateProcess(h: isize, exit_code: u32) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const PROCESS_TERMINATE: u32 = 0x0001;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 0x102;

    /// A child that starts a grandchild and waits: PowerShell, which starts ping for 300 seconds
    /// (its output into the same pipe, as a test a read-ahead job runs writes into `fewer run`'s)
    /// and writes the grandchild's id into `pid_file`.
    fn family(pid_file: &std::path::Path) -> Command {
        let script = format!(
            "$g = Start-Process -FilePath ping.exe -ArgumentList '-n','300','127.0.0.1' -NoNewWindow -PassThru; Set-Content -LiteralPath '{}' -Value $g.Id; Start-Sleep -Seconds 300",
            pid_file.display()
        );
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", &script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    }

    /// The grandchild, once the child has started it: a handle that tells when it ends (and can
    /// end it).
    fn grandchild(pid_file: &std::path::Path) -> isize {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(pid) = std::fs::read_to_string(pid_file).ok().and_then(|t| t.trim().parse::<u32>().ok()) {
                // SAFETY: a process's handle, to wait on and to end it; closed by the test
                let h = unsafe { OpenProcess(SYNCHRONIZE | PROCESS_TERMINATE, 0, pid) };
                assert!(h != 0, "the grandchild {pid} is not there");
                return h;
            }
            assert!(Instant::now() < end, "no grandchild after 60 s");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn a_group_stopped_at_its_time_ends_what_its_process_started() {
        let dir = std::env::temp_dir().join(format!("fewer-group-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // started in its group, the child starts the grandchild, and neither ends by itself
        let pid_file = dir.join("grandchild");
        let (mut p, group) = spawn_in_group(&mut family(&pid_file)).unwrap();
        let group = group.expect("a job object for the child");
        let mut out = p.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = out.read_to_end(&mut b);
            let _ = tx.send(b);
        });
        let g = grandchild(&pid_file);
        // the job's time, as read-ahead waits for it (ahead.rs, run_self_with), then stopped as
        // it stops a job: the group, then the child
        let deadline = Instant::now() + Duration::from_secs(2);
        let ended = loop {
            match p.try_wait().unwrap() {
                Some(st) => break Some(st),
                None if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
                None => break None,
            }
        };
        assert!(ended.is_none(), "the child ended by itself: {ended:?}");
        // SAFETY: the grandchild's handle, open
        assert_eq!(unsafe { WaitForSingleObject(g, 0) }, WAIT_TIMEOUT, "the grandchild ended by itself");
        assert!(group.stop());
        let _ = p.kill();
        p.wait().unwrap();
        // both gone: the grandchild ended, and the pipe they both wrote into ends, so read-ahead
        // reads the child's output to its end at once
        // SAFETY: as above
        let gone = unsafe { WaitForSingleObject(g, 10_000) };
        if gone != WAIT_OBJECT_0 {
            // SAFETY: as above (it must not outlive the test)
            unsafe { TerminateProcess(g, 1) };
        }
        // SAFETY: as above, closed once
        unsafe { CloseHandle(g) };
        assert_eq!(gone, WAIT_OBJECT_0, "the grandchild still runs once its group was stopped");
        assert!(rx.recv_timeout(Duration::from_secs(10)).is_ok(), "the child's output did not end");
        drop(group);

        // (without its group, as before: Child::kill ends the child alone, and the grandchild
        // runs on; ended here by its handle)
        let pid_file = dir.join("grandchild-alone");
        let mut p = family(&pid_file).spawn().unwrap();
        let g = grandchild(&pid_file);
        let _ = p.kill();
        p.wait().unwrap();
        // SAFETY: as above
        let ran_on = unsafe { WaitForSingleObject(g, 1_000) } == WAIT_TIMEOUT;
        // SAFETY: as above
        unsafe {
            TerminateProcess(g, 1);
            WaitForSingleObject(g, 10_000);
            CloseHandle(g);
        }
        assert!(ran_on, "Child::kill alone ended the grandchild too");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
