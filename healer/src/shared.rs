// SPDX-License-Identifier: GPL-2.0-or-later
// Shared types and constants for XFS Healer
// Translated from xfs_healer.h, healthevent.h, workqueue.h, systemd.h

#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(non_snake_case)]

pub use crate::types::*;

pub const _PATH_PROC_MOUNTS: &str = "/proc/self/mounts";
pub const VFS_FSPROP_AUTOFSCK_NAME: &str = "trusted.xfs:autofsck";
pub const FSPROP_MAX_VALUELEN: usize = 65536;

const XFS_HEALER_SVCNAME: &str = "xfs_healer@.service";
const XFS_SCRUB_SVCNAME: &str = "xfs_scrub@.service";

/// Translates from struct healer_ctx in xfs_healer.h
#[derive(Debug)]
pub struct HealerContext {
    /* CLI options */
    pub debug: bool,
    pub log: bool,
    pub everything: bool,
    pub foreground: bool,
    pub want_repair: bool,
    pub print_svcname: bool,
    pub support_check: bool,
    pub autofsck: bool,

    /* fd and fs geometry for mount */
    pub mnt: XfsFd,

    /* Shared reference to the user's mountpoint for logging */
    pub mntpoint: std::sync::Arc<str>,

    /* Shared reference to the getmntent fsname for reconnecting */
    pub fsname: Option<String>,

    /* Mount id for faster reconnecting */
    pub mnt_id: u64,

    /* weak file handle so we can reattach to filesystem */
    pub wh: Option<WeakHandle>,

    /* file stream of monitor and buffer */
    pub mon_fp: std::fs::File,
    pub mon_buf: Option<Vec<u8>>,

    /* coordinates logging printfs */
    pub conlock: std::sync::Mutex<()>,

    /* event queue */
    pub event_queue: WorkQueue,
    pub queue_active: bool,
}

impl HealerContext {
    pub fn new() -> Self {
        Self {
            debug: false, log: true, everything: false, foreground: false,
            want_repair: false, print_svcname: false, support_check: false,
            autofsck: true,
            mnt: XfsFd::EMPTY,
            mntpoint: std::sync::Arc::from(""),
            fsname: None, mnt_id: 0, wh: None,
            mon_fp: std::fs::File::create("/dev/null").unwrap(),
            mon_buf: None,
            conlock: std::sync::Mutex::new(()),
            event_queue: WorkQueue::new(),
            queue_active: false,
        }
    }

    pub fn has_rmapbt(&self) -> bool {
        self.mnt.fsgeom.flags.rmapbt()
    }
    pub fn has_parent(&self) -> bool {
        self.mnt.fsgeom.flags.parent()
    }
}

/// Translates struct hme_prefix
#[derive(Debug)]
pub struct HmePrefix {
    path: String,
    mountpoint: String,
}

impl HmePrefix {
    pub fn new(mountpoint: &str) -> Self {
        Self {
            path: String::new(),
            mountpoint: mountpoint.to_string(),
        }
    }
    pub fn has_path(&self) -> bool { !self.path.is_empty() }
    pub fn clear(&mut self) { self.path.clear(); }
    pub fn mountpoint(&self) -> &str { &self.mountpoint }
    pub fn path_str(&self) -> Option<&str> {
        if self.path.is_empty() { None } else { Some(&self.path) }
    }
}

pub use crate::weakhandle::WeakHandle;

/// Translates struct workqueue
pub struct WorkQueue {
    _ctx: *mut libc::c_void,
}
impl WorkQueue {
    pub fn new() -> Self { Self { _ctx: std::ptr::null_mut() } }
    pub fn terminate(&self) {}
    pub fn destroy(&self) {}
}

/// Translates enum repair_outcome
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RepairOutcome { Success, Failed, ProbablyOk, Unnecessary }

/// Translates enum fsprop_autofsck
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FspropAutofsck { Unset = 0, None, Check, Optimize, Repair }

/// Translates enum systemd_unit_manage
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SystemdUnitManage { Stop = 0, Start = 1, Restart = 2 }


pub unsafe fn hme_report_event(pfx: &HmePrefix, domain: u32, event_type: u32) {
    if pfx.has_path() {
        // eprintln!("[{} {}]", pfx.mountpoint(), pfx.path_str().unwrap());
    }
    match event_type {
        XFS_HEALTH_MONITOR_TYPE_SICK => { eprintln!("sick on {}", pfx.mountpoint()); }
        XFS_HEALTH_MONITOR_TYPE_LOST => { eprintln!("lost on {}", pfx.mountpoint()); }
        XFS_HEALTH_MONITOR_TYPE_RUNNING => { eprintln!("running on {}", pfx.mountpoint()); }
        XFS_HEALTH_MONITOR_TYPE_UNMOUNT => { eprintln!("unmount on {}", pfx.mountpoint()); }
        XFS_HEALTH_MONITOR_TYPE_SHUTDOWN => { eprintln!("shutdown on {}", pfx.mountpoint()); }
        _ => {}
    }
}

pub unsafe fn report_health_repair(pfx: &HmePrefix, domain: u32, _mask: u32, outcome: RepairOutcome) {
    let s = match outcome {
        RepairOutcome::Success => "REPAIR_OK",
        RepairOutcome::Failed => "REPAIR_FAILED",
        RepairOutcome::ProbablyOk => "REPAIR_PROBABLY_OK",
        RepairOutcome::Unnecessary => "REPAIR_UNNECESSARY",
    };
    eprintln!("repair {} domain={} result={}", s, domain, s);
}

extern "C" {
    fn weakhandle_alloc(fd: i32, mp: *const libc::c_char, mid: u64, fs: *const libc::c_char, whp: *mut *mut WeakHandle) -> i32;
    fn weakhandle_reopen(wh: *mut WeakHandle, fd: *mut i32, is_ok: *mut libc::c_void, data: *mut libc::c_void) -> i32;
    fn weakhandle_free(whp: *mut *mut WeakHandle);
    fn weakhandle_getpath_for(wh: *mut WeakHandle, ino: u64, gen: u32, path: *mut libc::c_char, plen: usize) -> i32;
    fn weakhandle_instance_unit_name(wh: *const WeakHandle, tpl: *const libc::c_char, un: *mut libc::c_char, unlen: usize) -> i32;
    fn xfd_open(xfd: *mut XfsFd, name: *const libc::c_char, flags: i32) -> i32;
    fn fd_to_handle(fd: i32, hanp: *mut *mut libc::c_void, hlen: *mut usize) -> i32;
    fn free_handle(hanp: *mut libc::c_void, hlen: usize);
    fn getmntent(f: *mut libc::FILE) -> *mut libc::c_void;
    fn endmntent(f: *mut libc::FILE);
    fn realpath(name: *const libc::c_char, resolved: *mut libc::c_char) -> *mut libc::c_char;
    fn libfrog_statmount(mnt_id: u64, ns_fd: i32, mask: u64, sm: *mut Statmount, sz: usize) -> i32;
    fn libfrog_statmount_sizeof(n: usize) -> usize;
    fn platform_nproc() -> i32;
    fn systemd_path_instance_unit_name(tpl: *const libc::c_char, path: *const libc::c_char, un: *mut libc::c_char, ulen: usize) -> i32;
    fn systemd_manage_unit(how: i32, un: *const libc::c_char) -> i32;
    fn systemd_service_exit(ret: i32) -> i32;
    fn systemd_service_exit_now(ret: i32) -> i32;
    fn fsprop_autofsck_read(val: *const libc::c_char) -> FspropAutofsck;
    fn repair_metadata(ctx: *mut HealerContext, pfx: *const HmePrefix, hme: *const HealthEvent) -> i32;
    fn healer_can_repair(ctx: *mut HealerContext) -> bool;
    fn run_full_repair(ctx: *mut HealerContext);
    fn lookup_path(_ctx: *mut HealerContext, _hme: *const HealthEvent, _pfx: *mut HmePrefix);
}
