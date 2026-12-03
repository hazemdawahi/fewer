//! Another process's command line, word by word as it was given (web.rs: the claude a command or a
//! hook runs under, which Claude Code names in CLAUDE_PID), read from the system with no process
//! started: macOS's sysctl KERN_PROCARGS2, Linux's /proc/PID/cmdline, Windows' NtQueryInformationProcess
//! (ProcessCommandLineInformation) split as the C runtime splits it (CommandLineToArgvW). None when
//! it cannot be read (another user's process, one that is gone).

/// The words of process `pid`'s command line (its program first).
pub fn args(pid: u32) -> Option<Vec<String>> {
    imp::args(pid)
}

/// The folder process `pid` works in (Mac and Linux; None on Windows), which a relative path on
/// its command line is from.
pub fn cwd(pid: u32) -> Option<std::path::PathBuf> {
    imp::cwd(pid)
}

/// The process that started process `pid` (Mac and Linux; None on Windows), read as its command
/// line is, with no process started: web.rs walks up to the claude a command runs under so, where
/// `ps` would take a millisecond or more for each step.
pub fn parent(pid: u32) -> Option<u32> {
    imp::parent(pid)
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{c_int, c_uint, c_void};

    unsafe extern "C" {
        fn sysctl(name: *mut c_int, namelen: c_uint, oldp: *mut c_void, oldlenp: *mut usize, newp: *mut c_void, newlen: usize) -> c_int;
        fn proc_pidinfo(pid: c_int, flavor: c_int, arg: u64, buffer: *mut c_void, size: c_int) -> c_int;
    }

    const CTL_KERN: c_int = 1;
    const KERN_ARGMAX: c_int = 8;
    const KERN_PROCARGS2: c_int = 49;
    /// PROC_PIDVNODEPATHINFO: struct proc_vnodepathinfo, the current folder's vnode_info_path
    /// (a 152-byte vnode_info, then its path in MAXPATHLEN bytes) then the root folder's
    const PROC_PIDVNODEPATHINFO: c_int = 9;
    const VNODE_INFO: usize = 152;
    const MAXPATHLEN: usize = 1024;
    /// PROC_PIDTBSDINFO: struct proc_bsdinfo (136 bytes), its parent's id (pbi_ppid) at byte 16
    const PROC_PIDTBSDINFO: c_int = 3;
    const BSDINFO: usize = 136;

    pub fn parent(pid: u32) -> Option<u32> {
        let mut buf = [0u32; BSDINFO / 4];
        // SAFETY: the call writes at most BSDINFO bytes into `buf` (u32s, aligned as the struct)
        let got = unsafe { proc_pidinfo(c_int::try_from(pid).ok()?, PROC_PIDTBSDINFO, 0, buf.as_mut_ptr().cast(), c_int::try_from(BSDINFO).ok()?) };
        // (pbi_pid, the fourth field, names the process asked about)
        (usize::try_from(got).ok()? == BSDINFO && buf[3] == pid).then_some(buf[4])
    }

    pub fn cwd(pid: u32) -> Option<std::path::PathBuf> {
        use std::os::unix::ffi::OsStrExt;
        let size = 2 * (VNODE_INFO + MAXPATHLEN);
        let mut buf = vec![0u64; size / 8];
        // SAFETY: the call writes at most `size` bytes into `buf` (u64s, so aligned as the struct)
        let got = unsafe { proc_pidinfo(c_int::try_from(pid).ok()?, PROC_PIDVNODEPATHINFO, 0, buf.as_mut_ptr().cast(), c_int::try_from(size).ok()?) };
        if usize::try_from(got).ok()? != size {
            return None;
        }
        // SAFETY: `buf` holds `size` initialized bytes
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), size) };
        let path = &bytes[VNODE_INFO..VNODE_INFO + MAXPATHLEN];
        let end = path.iter().position(|&c| c == 0)?;
        let p = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(&path[..end]));
        p.is_absolute().then_some(p)
    }

    pub fn args(pid: u32) -> Option<Vec<String>> {
        let mut argmax: c_int = 0;
        let mut len = std::mem::size_of::<c_int>();
        let mut mib = [CTL_KERN, KERN_ARGMAX];
        // SAFETY: asks for one int into `argmax`, whose size `len` gives
        if unsafe { sysctl(mib.as_mut_ptr(), 2, (&raw mut argmax).cast(), &mut len, std::ptr::null_mut(), 0) } != 0 || argmax <= 0 {
            return None;
        }
        let mut buf = vec![0u8; argmax as usize];
        let mut len = buf.len();
        let mut mib = [CTL_KERN, KERN_PROCARGS2, c_int::try_from(pid).ok()?];
        // SAFETY: the kernel writes at most `len` bytes into `buf` and sets `len` to what it wrote
        if unsafe { sysctl(mib.as_mut_ptr(), 3, buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) } != 0 {
            return None;
        }
        words(buf.get(..len)?)
    }

    /// KERN_PROCARGS2's layout: argc (an int), the executable's path, NULs, then argc words, each
    /// ending in a NUL (the environment follows).
    pub fn words(b: &[u8]) -> Option<Vec<String>> {
        let argc = usize::try_from(i32::from_ne_bytes(b.get(..4)?.try_into().ok()?)).ok()?;
        let mut rest = &b[4..];
        rest = &rest[rest.iter().position(|&c| c == 0)?..];
        rest = &rest[rest.iter().take_while(|&&c| c == 0).count()..];
        let out: Vec<String> = rest.split(|&c| c == 0).take(argc).map(|w| String::from_utf8_lossy(w).into_owned()).collect();
        (out.len() == argc).then_some(out)
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    pub fn cwd(pid: u32) -> Option<std::path::PathBuf> {
        std::fs::read_link(format!("/proc/{pid}/cwd")).ok().filter(|p| p.is_absolute())
    }

    /// /proc/PID/stat: the id, the name in parentheses (which may hold any character), the state,
    /// then the parent's id.
    pub fn parent(pid: u32) -> Option<u32> {
        let s = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
        let after = &s[s.iter().rposition(|&c| c == b')')? + 1..];
        std::str::from_utf8(after).ok()?.split_whitespace().nth(1)?.parse().ok()
    }

    pub fn args(pid: u32) -> Option<Vec<String>> {
        let b = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        let b = b.strip_suffix(&[0]).unwrap_or(&b);
        (!b.is_empty()).then(|| b.split(|&c| c == 0).map(|w| String::from_utf8_lossy(w).into_owned()).collect())
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn CloseHandle(h: isize) -> i32;
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtQueryInformationProcess(h: isize, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn CommandLineToArgvW(line: *const u16, argc: *mut i32) -> *mut *mut u16;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    /// PROCESSINFOCLASS's ProcessCommandLineInformation (Windows 8.1 and later)
    const PROCESS_COMMAND_LINE_INFORMATION: u32 = 60;

    /// (Windows keeps another process's folder in its memory, not to be read here)
    pub fn cwd(_pid: u32) -> Option<std::path::PathBuf> {
        None
    }

    /// (not read here: web.rs walks up with `ps` where it can)
    pub fn parent(_pid: u32) -> Option<u32> {
        None
    }

    pub fn args(pid: u32) -> Option<Vec<String>> {
        // SAFETY: a handle for querying, closed below
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if h == 0 {
            return None;
        }
        // (a UNICODE_STRING, then its text: room for 32K characters, 8-byte aligned)
        let mut buf = vec![0u64; 8 + 32_768 * 2 / 8];
        let size = u32::try_from(buf.len() * 8).ok()?;
        let mut ret = 0u32;
        // SAFETY: the call writes at most `size` bytes into `buf`
        let status = unsafe { NtQueryInformationProcess(h, PROCESS_COMMAND_LINE_INFORMATION, buf.as_mut_ptr().cast(), size, &mut ret) };
        // SAFETY: the handle opened above
        unsafe { CloseHandle(h) };
        if status < 0 {
            return None;
        }
        let base = buf.as_ptr().cast::<u8>();
        // (UNICODE_STRING: its length in bytes, its room, then a pointer to the text)
        let bytes = usize::from(u16::from_ne_bytes([buf[0].to_ne_bytes()[0], buf[0].to_ne_bytes()[1]]));
        let ptr = buf[1] as usize as *const u16;
        let start = base as usize + 16;
        let end = base as usize + buf.len() * 8;
        if bytes % 2 != 0 || (ptr as usize) < start || (ptr as usize).checked_add(bytes)? > end || (ptr as usize) % 2 != 0 {
            return None;
        }
        // SAFETY: the text lies inside `buf` (checked above), `bytes / 2` units long
        let mut line: Vec<u16> = unsafe { std::slice::from_raw_parts(ptr, bytes / 2) }.to_vec();
        line.push(0);
        let mut argc = 0i32;
        // SAFETY: a NUL-ended line; the array it gives is freed with LocalFree below
        let argv = unsafe { CommandLineToArgvW(line.as_ptr(), &mut argc) };
        if argv.is_null() {
            return None;
        }
        let mut out = Vec::new();
        for k in 0..usize::try_from(argc).unwrap_or(0) {
            // SAFETY: argv holds argc pointers to NUL-ended strings
            let w = unsafe { *argv.add(k) };
            let n = (0..).take_while(|&i| unsafe { *w.add(i) } != 0).count();
            // SAFETY: the n units before the NUL found above
            out.push(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(w, n) }));
        }
        // SAFETY: the array CommandLineToArgvW gave
        unsafe { LocalFree(argv.cast()) };
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(unix)]
    fn a_processs_words_as_given() {
        // a child with words that have spaces, quotes and nothing in them, read back exactly
        let words = ["30", "a b", "\"q\"", "", "--settings={\"x\": 1}"];
        let dir = std::fs::canonicalize(std::env::temp_dir()).unwrap();
        let mut c = std::process::Command::new("/bin/sleep").args(&words[..1]).current_dir(&dir).spawn().unwrap();
        let (got, cwd, parent) = (super::args(c.id()), super::cwd(c.id()), super::parent(c.id()));
        let _ = c.kill();
        let _ = c.wait();
        assert_eq!(got.as_deref().map(|w| &w[1..]), Some(&["30".to_string()][..]), "{got:?}");
        assert_eq!(cwd.map(|p| std::fs::canonicalize(p).unwrap()), Some(dir), "its folder");
        assert_eq!(parent, Some(std::process::id()), "the process that started it");
        assert_eq!(super::parent(u32::MAX - 7), None);
        #[cfg(target_os = "macos")]
        {
            let mut b = 5i32.to_ne_bytes().to_vec();
            b.extend(b"/bin/x\0\0\0\0x\0");
            for w in &words {
                b.extend(w.as_bytes());
                b.push(0);
            }
            b.extend(b"HOME=/h\0");
            assert_eq!(super::imp::words(&b), Some(vec!["x".to_string(), "30".into(), "a b".into(), "\"q\"".into(), String::new()]));
        }
        assert_eq!(super::args(u32::MAX - 7), None);
    }
}
