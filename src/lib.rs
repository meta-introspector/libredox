//! Redox-specific system library.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "call")]
use self::error::{Error, Result};

pub mod error {
    use super::*;

    #[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
    // TODO: Define as enum?
    pub struct Error {
        // TODO: NonZeroU16? "success" is not an error.
        errno: u16,
    }

    impl Error {
        pub fn new(errno: errno::Errno) -> Self {
            Self {
                errno: errno.try_into().unwrap_or(u16::MAX),
            }
        }
        pub fn errno(self) -> errno::Errno {
            self.errno.into()
        }
        pub fn is_wouldblock(self) -> bool {
            matches!(self.errno(), errno::EAGAIN | errno::EWOULDBLOCK)
        }
        pub fn is_interrupt(self) -> bool {
            self.errno() == errno::EINTR
        }
        pub fn mux(res: Result<usize, Self>) -> usize {
            match res {
                // TODO: Ensure success cannot overlap with error values.
                Ok(success) => success,
                Err(error) => usize::wrapping_neg(usize::from(error.errno)),
            }
        }
        pub fn demux(res: usize) -> Result<usize, Self> {
            if res > usize::wrapping_neg(4096) {
                Err(Self {
                    errno: res.wrapping_neg().try_into().expect("2^BITS - res < 4096"),
                })
            } else {
                Ok(res)
            }
        }
        #[cfg(feature = "call")]
        pub fn description(self, buf: &mut [u8]) -> &str {
            call::strerror(self.errno, buf).map_or("unknown error", |(desc, _)| desc)
        }
    }

    impl core::fmt::Display for Error {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            #[cfg(feature = "call")]
            {
                write!(f, "{}", self.description(&mut [0; 256]))
            }
            #[cfg(not(feature = "call"))]
            {
                write!(f, "Error {} (strerror unavailable)", self.errno)
            }
        }
    }
    impl core::fmt::Debug for Error {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            #[cfg(feature = "call")]
            {
                write!(
                    f,
                    "Error `{}` {}",
                    self.description(&mut [0; 256]),
                    self.errno
                )
            }
            #[cfg(not(feature = "call"))]
            {
                write!(f, "Error {} (strerror unavailable)", self.errno)
            }
        }
    }
    #[cfg(feature = "redox_syscall")]
    impl From<syscall::Error> for Error {
        fn from(value: syscall::Error) -> Self {
            Self {
                errno: value.errno.try_into().unwrap_or(u16::MAX),
            }
        }
    }
    #[cfg(feature = "redox_syscall")]
    impl From<Error> for syscall::Error {
        fn from(value: Error) -> Self {
            Self::new(value.errno())
        }
    }
    #[cfg(feature = "std")]
    impl From<Error> for std::io::Error {
        fn from(value: Error) -> Self {
            Self::from_raw_os_error(value.errno.into())
        }
    }

    #[cfg(feature = "std")]
    impl std::error::Error for Error {}

    pub type Result<T, E = Error> = core::result::Result<T, E>;
}

pub mod flag {
    pub type Clockno = u32;
    pub type Flagno = u32;
    pub type Protno = u32;
    pub type Signo = u32;

    // O_flags are all in the upper 16 bits, so they can be combined with mode flags in the lower 16 bits.
    pub const O_RDONLY: Flagno = 0x0001_0000;
    pub const O_WRONLY: Flagno = 0x0002_0000;
    pub const O_RDWR: Flagno = 0x0003_0000;
    pub const O_ACCMODE: Flagno = 0x0003_0000;
    pub const O_NONBLOCK: Flagno = 0x0004_0000;
    pub const O_APPEND: Flagno = 0x0008_0000;
    pub const O_SHLOCK: Flagno = 0x0010_0000;
    pub const O_EXLOCK: Flagno = 0x0020_0000;
    pub const O_ASYNC: Flagno = 0x0040_0000;
    pub const O_FSYNC: Flagno = 0x0080_0000;
    pub const O_CLOEXEC: Flagno = 0x0100_0000;
    pub const O_CREAT: Flagno = 0x0200_0000;
    pub const O_TRUNC: Flagno = 0x0400_0000;
    pub const O_EXCL: Flagno = 0x0800_0000;
    pub const O_DIRECTORY: Flagno = 0x1000_0000;
    pub const O_PATH: Flagno = 0x2000_0000;
    pub const O_SYMLINK: Flagno = 0x4000_0000;
    pub const O_NOFOLLOW: Flagno = 0x8000_0000;

    pub const CLOCK_REALTIME: Clockno = 1;
    pub const CLOCK_MONOTONIC: Clockno = 4;

    pub const SIG_BLOCK: Signo = 0;
    pub const SIG_UNBLOCK: Signo = 1;
    pub const SIG_SETMASK: Signo = 2;

    pub const SIGHUP: Signo = 1;
    pub const SIGINT: Signo = 2;
    pub const SIGQUIT: Signo = 3;
    pub const SIGILL: Signo = 4;
    pub const SIGTRAP: Signo = 5;
    pub const SIGABRT: Signo = 6;
    pub const SIGBUS: Signo = 7;
    pub const SIGFPE: Signo = 8;
    pub const SIGKILL: Signo = 9;
    pub const SIGUSR1: Signo = 10;
    pub const SIGSEGV: Signo = 11;
    pub const SIGUSR2: Signo = 12;
    pub const SIGPIPE: Signo = 13;
    pub const SIGALRM: Signo = 14;
    pub const SIGTERM: Signo = 15;
    pub const SIGSTKFLT: Signo = 16;
    pub const SIGCHLD: Signo = 17;
    pub const SIGCONT: Signo = 18;
    pub const SIGTSTP: Signo = 20;
    pub const SIGTTIN: Signo = 21;
    pub const SIGTTOU: Signo = 22;
    pub const SIGURG: Signo = 23;
    pub const SIGXFSZ: Signo = 25;
    pub const SIGVTALRM: Signo = 26;
    pub const SIGPROF: Signo = 27;
    pub const SIGWINCH: Signo = 28;
    pub const SIGIO: Signo = 29;
    pub const SIGPWR: Signo = 30;
    pub const SIGSYS: Signo = 31;

    pub const MAP_SHARED: Flagno = 0x0001;
    pub const MAP_PRIVATE: Flagno = 0x0002;

    pub const PROT_NONE: Protno = 0x0000;
    pub const PROT_READ: Protno = 0x0004;
    pub const PROT_WRITE: Protno = 0x0002;
    pub const PROT_EXEC: Protno = 0x0001;
}

pub mod errno {
    use core::ffi::c_int;
    pub type Errno = c_int;

    pub const EPERM: Errno = 1; /* Operation not permitted */
    pub const ENOENT: Errno = 2; /* No such file or directory */
    pub const ESRCH: Errno = 3; /* No such process */
    pub const EINTR: Errno = 4; /* Interrupted system call */
    pub const EIO: Errno = 5; /* I/O error */
    pub const ENXIO: Errno = 6; /* No such device or address */
    pub const E2BIG: Errno = 7; /* Argument list too long */
    pub const ENOEXEC: Errno = 8; /* Exec format error */
    pub const EBADF: Errno = 9; /* Bad file number */
    pub const ECHILD: Errno = 10; /* No child processes */
    pub const EAGAIN: Errno = 11; /* Try again */
    pub const ENOMEM: Errno = 12; /* Out of memory */
    pub const EACCES: Errno = 13; /* Permission denied */
    pub const EFAULT: Errno = 14; /* Bad address */
    pub const ENOTBLK: Errno = 15; /* Block device required */
    pub const EBUSY: Errno = 16; /* Device or resource busy */
    pub const EEXIST: Errno = 17; /* File exists */
    pub const EXDEV: Errno = 18; /* Cross-device link */
    pub const ENODEV: Errno = 19; /* No such device */
    pub const ENOTDIR: Errno = 20; /* Not a directory */
    pub const EISDIR: Errno = 21; /* Is a directory */
    pub const EINVAL: Errno = 22; /* Invalid argument */
    pub const ENFILE: Errno = 23; /* File table overflow */
    pub const EMFILE: Errno = 24; /* Too many open files */
    pub const ENOTTY: Errno = 25; /* Not a typewriter */
    pub const ETXTBSY: Errno = 26; /* Text file busy */
    pub const EFBIG: Errno = 27; /* File too large */
    pub const ENOSPC: Errno = 28; /* No space left on device */
    pub const ESPIPE: Errno = 29; /* Illegal seek */
    pub const EROFS: Errno = 30; /* Read-only file system */
    pub const EMLINK: Errno = 31; /* Too many links */
    pub const EPIPE: Errno = 32; /* Broken pipe */
    pub const EDOM: Errno = 33; /* Math argument out of domain of func */
    pub const ERANGE: Errno = 34; /* Math result not representable */
    pub const EDEADLK: Errno = 35; /* Resource deadlock would occur */
    pub const ENAMETOOLONG: Errno = 36; /* File name too long */
    pub const ENOLCK: Errno = 37; /* No record locks available */
    pub const ENOSYS: Errno = 38; /* Function not implemented */
    pub const ENOTEMPTY: Errno = 39; /* Directory not empty */
    pub const ELOOP: Errno = 40; /* Too many symbolic links encountered */
    pub const EWOULDBLOCK: Errno = 41; /* Operation would block */
    pub const ENOMSG: Errno = 42; /* No message of desired type */
    pub const EIDRM: Errno = 43; /* Identifier removed */
    pub const ECHRNG: Errno = 44; /* Channel number out of range */
    pub const EL2NSYNC: Errno = 45; /* Level 2 not synchronized */
    pub const EL3HLT: Errno = 46; /* Level 3 halted */
    pub const EL3RST: Errno = 47; /* Level 3 reset */
    pub const ELNRNG: Errno = 48; /* Link number out of range */
    pub const EUNATCH: Errno = 49; /* Protocol driver not attached */
    pub const ENOCSI: Errno = 50; /* No CSI structure available */
    pub const EL2HLT: Errno = 51; /* Level 2 halted */
    pub const EBADE: Errno = 52; /* Invalid exchange */
    pub const EBADR: Errno = 53; /* Invalid request descriptor */
    pub const EXFULL: Errno = 54; /* Exchange full */
    pub const ENOANO: Errno = 55; /* No anode */
    pub const EBADRQC: Errno = 56; /* Invalid request code */
    pub const EBADSLT: Errno = 57; /* Invalid slot */

    pub const EDEADLOCK: Errno = 58; /* Resource deadlock would occur */
    pub const EBFONT: Errno = 59; /* Bad font file format */
    pub const ENOSTR: Errno = 60; /* Device not a stream */
    //pub const ENODATA: Errno = 61; /* No data available */
    pub const ETIME: Errno = 62; /* Timer expired */
    pub const ENOSR: Errno = 63; /* Out of streams resources */
    pub const ENONET: Errno = 64; /* Machine is not on the network */
    pub const ENOPKG: Errno = 65; /* Package not installed */
    pub const EREMOTE: Errno = 66; /* Object is remote */
    //pub const ENOLINK: Errno = 67; /* Link has been severed */
    pub const EADV: Errno = 68; /* Advertise error */
    pub const ESRMNT: Errno = 69; /* Srmount error */
    pub const ECOMM: Errno = 70; /* Communication error on send */
    pub const EPROTO: Errno = 71; /* Protocol error */
    pub const EMULTIHOP: Errno = 72; /* Multihop attempted */
    pub const EDOTDOT: Errno = 73; /* RFS specific error */
    pub const EBADMSG: Errno = 74; /* Not a data message */
    pub const EOVERFLOW: Errno = 75; /* Value too large for defined data type */
    pub const ENOTUNIQ: Errno = 76; /* Name not unique on network */
    pub const EBADFD: Errno = 77; /* File descriptor in bad state */
    pub const EREMCHG: Errno = 78; /* Remote address changed */
    pub const ELIBACC: Errno = 79; /* Can not access a needed shared library */
    pub const ELIBBAD: Errno = 80; /* Accessing a corrupted shared library */
    pub const ELIBSCN: Errno = 81; /* .lib section in a.out corrupted */
    /* Attempting to link in too many shared libraries */
    pub const ELIBMAX: Errno = 82;
    pub const ELIBEXEC: Errno = 83; /* Cannot exec a shared library directly */
    pub const EILSEQ: Errno = 84; /* Illegal byte sequence */
    /* Interrupted system call should be restarted */
    pub const ERESTART: Errno = 85;
    pub const ESTRPIPE: Errno = 86; /* Streams pipe error */
    pub const EUSERS: Errno = 87; /* Too many users */
    pub const ENOTSOCK: Errno = 88; /* Socket operation on non-socket */
    pub const EDESTADDRREQ: Errno = 89; /* Destination address required */
    pub const EMSGSIZE: Errno = 90; /* Message too long */
    pub const EPROTOTYPE: Errno = 91; /* Protocol wrong type for socket */
    pub const ENOPROTOOPT: Errno = 92; /* Protocol not available */
    pub const EPROTONOSUPPORT: Errno = 93; /* Protocol not supported */
    pub const ESOCKTNOSUPPORT: Errno = 94; /* Socket type not supported */
    /* Operation not supported on transport endpoint */
    pub const EOPNOTSUPP: Errno = 95;
    //pub const ENOTSUP: Errno = EOPNOTSUPP;
    pub const EPFNOSUPPORT: Errno = 96; /* Protocol family not supported */
    /* Address family not supported by protocol */
    pub const EAFNOSUPPORT: Errno = 97;
    pub const EADDRINUSE: Errno = 98; /* Address already in use */
    pub const EADDRNOTAVAIL: Errno = 99; /* Cannot assign requested address */
    pub const ENETDOWN: Errno = 100; /* Network is down */
    pub const ENETUNREACH: Errno = 101; /* Network is unreachable */
    /* Network dropped connection because of reset */
    pub const ENETRESET: Errno = 102;
    pub const ECONNABORTED: Errno = 103; /* Software caused connection abort */
    pub const ECONNRESET: Errno = 104; /* Connection reset by peer */
    pub const ENOBUFS: Errno = 105; /* No buffer space available */
    pub const EISCONN: Errno = 106; /* Transport endpoint is already connected */
    pub const ENOTCONN: Errno = 107; /* Transport endpoint is not connected */
    /* Cannot send after transport endpoint shutdown */
    pub const ESHUTDOWN: Errno = 108;
    pub const ETOOMANYREFS: Errno = 109; /* Too many references: cannot splice */
    pub const ETIMEDOUT: Errno = 110; /* Connection timed out */
    pub const ECONNREFUSED: Errno = 111; /* Connection refused */
    pub const EHOSTDOWN: Errno = 112; /* Host is down */
    pub const EHOSTUNREACH: Errno = 113; /* No route to host */
    pub const EALREADY: Errno = 114; /* Operation already in progress */
    pub const EINPROGRESS: Errno = 115; /* Operation now in progress */
    pub const ESTALE: Errno = 116; /* Stale NFS file handle */
    pub const EUCLEAN: Errno = 117; /* Structure needs cleaning */
    pub const ENOTNAM: Errno = 118; /* Not a XENIX named type file */
    pub const ENAVAIL: Errno = 119; /* No XENIX semaphores available */
    pub const EISNAM: Errno = 120; /* Is a named type file */

    pub const EREMOTEIO: Errno = 121; /* Remote I/O error */
    pub const EDQUOT: Errno = 122; /* Quota exceeded */
    pub const ENOMEDIUM: Errno = 123; /* No medium found */
    pub const EMEDIUMTYPE: Errno = 124; /* Wrong medium type */
    pub const ECANCELED: Errno = 125; /* Operation Canceled */
    pub const ENOKEY: Errno = 126; /* Required key not available */
    pub const EKEYEXPIRED: Errno = 127; /* Key has expired */
    pub const EKEYREVOKED: Errno = 128; /* Key has been revoked */
    pub const EKEYREJECTED: Errno = 129; /* Key was rejected by service */
    pub const EOWNERDEAD: Errno = 130; /* Owner died */
    pub const ENOTRECOVERABLE: Errno = 131; /* State not recoverable */
}

#[allow(non_camel_case_types)]
pub mod data {
    use core::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct SigAction {
        pub sa_flags: u64,
        pub sa_mask: u64,
        // sa_sigaction and sa_restorer with both either be 64 bit or 32 bit, depending on the target architecture.
        // So they will be self-aligning.
        pub sa_sigaction: usize,
        pub sa_restorer: Option<extern "C" fn()>,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Stat {
        pub st_dev: u64,
        pub st_ino: u64,
        pub st_rdev: u64,
        pub st_size: u64,
        pub st_blksize: u64,
        pub st_blocks: u64,

        // All times use 64-bit seconds to avoid the year 2038 problem.
        pub st_atime: i64,
        pub st_mtime: i64,
        pub st_ctime: i64,
        pub st_atime_nsec: i32,
        pub st_mtime_nsec: i32,
        pub st_ctime_nsec: i32,

        pub st_nlink: u32,
        pub st_uid: u32,
        pub st_gid: u32,
        pub st_mode: u16,
        _pad: [u8; 6],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct StatVfs {
        // TODO: This was all `c_ulong` in the original import from libc, but other areas of Redox seem to
        // prefer `u64`. Embracing u64 makes alignemnt easy.
        pub f_bsize: u64,
        pub f_frsize: u64,
        pub f_blocks: u64,
        pub f_bfree: u64,
        pub f_bavail: u64,
        pub f_files: u64,
        pub f_ffree: u64,
        pub f_favail: u64,
        pub f_fsid: u64,
        pub f_flag: u64,
        pub f_namemax: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct TimeSpec {
        // Use 64-bit seconds to avoid the year 2038 problem.
        pub tv_sec: i64,
        pub tv_nsec: i32,
        _pad: [u8; 4],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct IoVec {
        pub iov_base: *mut c_void,
        pub iov_len: usize,
    }

    // TODO: Remove
    pub fn timespec_from_mut_bytes(bytes: &mut [u8]) -> &mut TimeSpec {
        assert!(bytes.len() >= core::mem::size_of::<TimeSpec>());
        assert_eq!(
            bytes.as_ptr() as usize % core::mem::align_of::<TimeSpec>(),
            0
        );
        unsafe { &mut *bytes.as_mut_ptr().cast() }
    }
    // TODO: Remove
    pub fn timespec_from_bytes(bytes: &[u8]) -> &TimeSpec {
        assert!(bytes.len() >= core::mem::size_of::<TimeSpec>());
        assert_eq!(
            bytes.as_ptr() as usize % core::mem::align_of::<TimeSpec>(),
            0
        );
        unsafe { &*bytes.as_ptr().cast() }
    }

    #[cfg(target_os = "redox")]
    pub use libc::sigset_t as SigSet;

    // TODO: Should libredox compile on non-Redox platforms?
    #[cfg(not(target_os = "redox"))]
    pub type SigSet = u64;
}

#[cfg(feature = "call")]
type RawResult = usize;

#[cfg(feature = "call")]
#[allow(dead_code)]
extern "C" {
    // NOTE: Although there are version suffixes, there'd have to be strong reasons for adding new
    // version.
    fn redox_open_v1(path_base: *const u8, path_len: usize, flags: u32, mode: u16) -> RawResult;
    fn redox_openat_v1(fd: usize, buf: *const u8, path_len: usize, flags: u32) -> RawResult;
    fn redox_dup_v1(fd: usize, buf: *const u8, len: usize) -> RawResult;
    fn redox_dup2_v1(old_fd: usize, new_fd: usize, buf: *const u8, len: usize) -> RawResult;
    fn redox_read_v1(fd: usize, dst_base: *mut u8, dst_len: usize) -> RawResult;
    fn redox_write_v1(fd: usize, src_base: *const u8, src_len: usize) -> RawResult;
    fn redox_fsync_v1(fd: usize) -> RawResult;
    fn redox_fdatasync_v1(fd: usize) -> RawResult;
    fn redox_fchmod_v1(fd: usize, new_mode: u16) -> RawResult;
    fn redox_fchown_v1(fd: usize, new_uid: u32, new_gid: u32) -> RawResult;
    fn redox_fpath_v1(fd: usize, dst_base: *mut u8, dst_len: usize) -> RawResult;
    fn redox_fstat_v1(fd: usize, dst: *mut data::Stat) -> RawResult;
    fn redox_fstatvfs_v1(fd: usize, dst: *mut data::StatVfs) -> RawResult;
    fn redox_futimens_v1(fd: usize, times: *const data::TimeSpec) -> RawResult;
    fn redox_close_v1(fd: usize) -> RawResult;

    // NOTE: While the Redox kernel currently doesn't distinguish between threads and processes,
    // the return value of this function is expected to be treated as a process ID and not a thread
    // ID.
    fn redox_get_pid_v1() -> RawResult;

    fn redox_get_euid_v1() -> RawResult;
    fn redox_get_ruid_v1() -> RawResult;
    fn redox_get_egid_v1() -> RawResult;
    fn redox_get_rgid_v1() -> RawResult;
    fn redox_setrens_v1(rns: usize, ens: usize) -> RawResult;
    fn redox_mkns_v1(names: *const data::IoVec, num_names: usize, _flags: flag::Flagno) -> RawResult;

    fn redox_kill_v1(pid: usize, signal: flag::Signo) -> RawResult;
    fn redox_waitpid_v1(pid: usize, status: *mut i32, options: u32) -> RawResult;

    fn redox_sigprocmask_v1(how: u32, new: *const u64, old: *mut u64) -> RawResult;
    fn redox_sigaction_v1(
        signal: flag::Signo,
        new: *const data::SigAction,
        old: *mut data::SigAction,
    ) -> RawResult;

    fn redox_clock_gettime_v1(clock: flag::Clockno, ts: *mut data::TimeSpec) -> RawResult;

    fn redox_mmap_v1(
        addr: *mut (),
        unaligned_len: usize,
        prot: flag::Protno,
        flags: flag::Flagno,
        fd: usize,
        offset: u64,
    ) -> RawResult;
    fn redox_munmap_v1(addr: *mut (), unaligned_len: usize) -> RawResult;

    fn redox_strerror_v1(dst: *mut u8, dst_len: *mut usize, error: errno::Errno) -> RawResult;
}

#[cfg(feature = "call")]
pub struct Fd(usize);

#[cfg(feature = "call")]
impl Fd {
    #[inline]
    pub fn open(path: &str, flags: flag::Flagno, mode: u16) -> Result<Self> {
        Ok(Self(call::open(path, flags, mode)?))
    }
    pub fn openat(&self, path: &str, flags: flag::Flagno) -> Result<Self> {
        Ok(Self(call::openat(self.raw(), path, flags)?))
    }
    #[inline]
    pub fn dup(&self, buf: &[u8]) -> Result<usize> {
        call::dup(self.raw(), buf)
    }
    #[inline]
    pub fn dup2(&self, new_fd: usize, buf: &[u8]) -> Result<usize> {
        call::dup2(self.raw(), new_fd, buf)
    }

    #[inline]
    pub const fn raw(&self) -> usize {
        self.0
    }

    #[inline]
    pub fn into_raw(self) -> usize {
        let raw = self.raw();
        core::mem::forget(self);
        raw
    }

    #[inline]
    pub fn read(&self, buf: &mut [u8]) -> Result<usize> {
        call::read(self.raw(), buf)
    }
    #[inline]
    pub fn write(&self, buf: &[u8]) -> Result<usize> {
        call::write(self.raw(), buf)
    }
    #[inline]
    pub fn fpath(&self, path: &mut [u8]) -> Result<usize> {
        call::fpath(self.raw(), path)
    }
    #[inline]
    pub fn fsync(&self) -> Result<()> {
        call::fsync(self.raw())
    }
    #[inline]
    pub fn fdatasync(&self) -> Result<()> {
        call::fdatasync(self.raw())
    }

    #[inline]
    pub fn chmod(&self, new_mode: u16) -> Result<()> {
        call::fchmod(self.raw(), new_mode)
    }
    #[inline]
    pub fn chown(&self, new_uid: u32, new_gid: u32) -> Result<()> {
        call::fchown(self.raw(), new_uid, new_gid)
    }
    pub fn stat(&self) -> Result<data::Stat> {
        call::fstat(self.raw())
    }
    pub fn statvfs(&self) -> Result<data::StatVfs> {
        call::fstatvfs(self.raw())
    }
    // TODO: futimens
    #[inline]
    pub fn close(self) -> Result<()> {
        call::close(self.into_raw())
    }
}
#[cfg(feature = "call")]
impl Drop for Fd {
    fn drop(&mut self) {
        let _ = unsafe { redox_close_v1(self.0) };
    }
}

#[cfg(feature = "call")]
pub mod call {
    use core::mem::MaybeUninit;

    use super::*;

    /// flags and mode are binary compatible with libc
    #[inline]
    pub fn open(path: impl AsRef<str>, flags: flag::Flagno, mode: u16) -> Result<usize> {
        let path = path.as_ref();
        Error::demux(unsafe { redox_open_v1(path.as_ptr(), path.len(), flags, mode) })
    }
    #[inline]
    pub fn openat(fd: usize, path: impl AsRef<[u8]>, flags: flag::Flagno) -> Result<usize> {
        let path = path.as_ref();
        Error::demux(unsafe { redox_openat_v1(fd, path.as_ptr(), path.len(), flags) })
    }
    #[inline]
    pub fn dup(fd: usize, buf: impl AsRef<[u8]>) -> Result<usize> {
        let buf = buf.as_ref();
        Error::demux(unsafe { redox_dup_v1(fd, buf.as_ptr(), buf.len()) })
    }
    #[inline]
    pub fn dup2(old_fd: usize, new_fd: usize, buf: impl AsRef<[u8]>) -> Result<usize> {
        let buf = buf.as_ref();
        Error::demux(unsafe { redox_dup2_v1(old_fd, new_fd, buf.as_ptr(), buf.len()) })
    }
    #[inline]
    pub fn read(raw_fd: usize, buf: &mut [u8]) -> Result<usize> {
        Error::demux(unsafe { redox_read_v1(raw_fd, buf.as_mut_ptr(), buf.len()) })
    }
    #[inline]
    pub fn write(raw_fd: usize, buf: &[u8]) -> Result<usize> {
        Error::demux(unsafe { redox_write_v1(raw_fd, buf.as_ptr(), buf.len()) })
    }
    #[inline]
    pub fn fsync(raw_fd: usize) -> Result<()> {
        Error::demux(unsafe { redox_fsync_v1(raw_fd) }).map(|_| ())
    }
    #[inline]
    pub fn fdatasync(raw_fd: usize) -> Result<()> {
        Error::demux(unsafe { redox_fdatasync_v1(raw_fd) }).map(|_| ())
    }
    #[inline]
    pub fn fchmod(raw_fd: usize, new_mode: u16) -> Result<()> {
        Error::demux(unsafe { redox_fchmod_v1(raw_fd, new_mode) })?;
        Ok(())
    }
    #[inline]
    pub fn fchown(raw_fd: usize, new_uid: u32, new_gid: u32) -> Result<()> {
        Error::demux(unsafe { redox_fchown_v1(raw_fd, new_uid, new_gid) })?;
        Ok(())
    }
    #[inline]
    pub fn fpath(raw_fd: usize, buf: &mut [u8]) -> Result<usize> {
        Error::demux(unsafe { redox_fpath_v1(raw_fd, buf.as_mut_ptr(), buf.len()) })
    }
    #[inline]
    pub fn fstat(raw_fd: usize) -> Result<data::Stat> {
        unsafe {
            let mut ret = MaybeUninit::uninit();
            Error::demux(redox_fstat_v1(raw_fd, ret.as_mut_ptr()))?;
            Ok(ret.assume_init())
        }
    }
    #[inline]
    pub fn fstatvfs(raw_fd: usize) -> Result<data::StatVfs> {
        unsafe {
            let mut ret = MaybeUninit::uninit();
            Error::demux(redox_fstatvfs_v1(raw_fd, ret.as_mut_ptr()))?;
            Ok(ret.assume_init())
        }
    }
    #[inline]
    pub fn futimens(raw_fd: usize, times: &[data::TimeSpec; 2]) -> Result<()> {
        Error::demux(unsafe { redox_futimens_v1(raw_fd, times.as_ptr()) })?;
        Ok(())
    }
    #[inline]
    pub fn close(raw_fd: usize) -> Result<()> {
        Error::demux(unsafe { redox_close_v1(raw_fd) })?;
        Ok(())
    }

    #[inline]
    pub fn geteuid() -> Result<usize> {
        Error::demux(unsafe { redox_get_euid_v1() })
    }

    #[inline]
    pub fn getruid() -> Result<usize> {
        Error::demux(unsafe { redox_get_ruid_v1() })
    }

    #[inline]
    pub fn getegid() -> Result<usize> {
        Error::demux(unsafe { redox_get_egid_v1() })
    }
    #[inline]
    pub fn getrgid() -> Result<usize> {
        Error::demux(unsafe { redox_get_rgid_v1() })
    }
    #[inline]
    pub fn getpid() -> Result<usize> {
        Error::demux(unsafe { redox_get_pid_v1() })
    }
    #[inline]
    pub fn setrens(rns: usize, ens: usize) -> Result<usize> {
        Error::demux(unsafe { redox_setrens_v1(rns, ens) })
    }
    #[inline]
    pub fn waitpid(pid: usize, status: &mut i32, options: i32) -> Result<usize> {
        Error::demux(unsafe { redox_waitpid_v1(pid, status as *mut i32, options as u32) })
    }
    #[inline]
    pub fn kill(pid: usize, signal: flag::Signo) -> Result<()> {
        Error::demux(unsafe { redox_kill_v1(pid, signal) }).map(|_| ())
    }
    #[inline]
    pub fn clock_gettime(clock: flag::Clockno) -> Result<data::TimeSpec> {
        unsafe {
            let mut ret = MaybeUninit::uninit();
            Error::demux(redox_clock_gettime_v1(clock, ret.as_mut_ptr()))?;
            Ok(ret.assume_init())
        }
    }
    #[inline]
    pub fn sigprocmask(
        how: i32,
        newmask: Option<&data::SigSet>,
        oldmask: Option<&mut data::SigSet>,
    ) -> Result<()> {
        Error::demux(unsafe {
            redox_sigprocmask_v1(
                how as u32,
                newmask.map_or(core::ptr::null(), |m| m),
                oldmask.map_or(core::ptr::null_mut(), |m| m),
            )
        })
        .map(|_| ())
    }
    #[inline]
    pub fn sigaction(
        signal: flag::Signo,
        newact: Option<&data::SigAction>,
        oldact: Option<&mut data::SigAction>,
    ) -> Result<()> {
        Error::demux(unsafe {
            redox_sigaction_v1(
                signal,
                newact.map_or(core::ptr::null(), |m| m),
                oldact.map_or(core::ptr::null_mut(), |m| m),
            )
        })
        .map(|_| ())
    }

    #[derive(Clone, Copy, Debug)]
    pub struct MmapArgs {
        pub addr: *mut (),
        pub length: usize,
        pub prot: flag::Protno,
        pub flags: flag::Flagno,
        pub fd: usize,
        pub offset: u64,
    }
    #[inline]
    pub unsafe fn mmap(args: MmapArgs) -> Result<*mut ()> {
        Error::demux(redox_mmap_v1(
            args.addr,
            args.length,
            args.prot,
            args.flags,
            args.fd,
            args.offset,
        ))
        .map(|addr| addr as *mut ())
    }
    #[inline]
    pub unsafe fn munmap(addr: *mut (), length: usize) -> Result<()> {
        Error::demux(redox_munmap_v1(addr, length)).map(|_| ())
    }

    #[inline]
    pub fn strerror(error: u16, desc: &mut [u8]) -> Option<(&str, usize)> {
        unsafe {
            let mut len_inout = desc.len();
            let copied_len = Error::demux(redox_strerror_v1(
                desc.as_mut_ptr(),
                &mut len_inout,
                error.into(),
            ))
            .ok()?;
            Some((
                core::str::from_utf8_unchecked(&desc[..copied_len]),
                len_inout,
            ))
        }
    }

    #[inline]
    #[cfg(feature = "mkns")]
    pub fn mkns(names: &[ioslice::IoSlice]) -> Result<usize> {
        // no-op
        let iovecs = ioslice::IoSlice::cast_to_raw_iovecs(names);

        unsafe { Error::demux(redox_mkns_v1(iovecs.as_ptr(), iovecs.len(), 0)) }
    }
}
