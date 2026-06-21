// SPDX-License-Identifier: GPL-2.0-or-later
// XFS Healer - main health monitor daemon binary
// Translated from xfs_healer.c

pub(crate) use crate::types;
use crate::types::*;
use crate::shared::*;
use crate::repair::*;
use crate::weakhandle::*;
use crate::stubs::{getmntent, endmntent, realpath};

fn progname() -> &'static str {
    const NAME: &'static str = "xfs_healer";
    NAME
}

unsafe fn event_not_actionable(event_type: u32) -> bool {
    matches!(
        event_type,
        types::XFS_HEALTH_MONITOR_TYPE_LOST
        | types::XFS_HEALTH_MONITOR_TYPE_RUNNING
        | types::XFS_HEALTH_MONITOR_TYPE_UNMOUNT
        | types::XFS_HEALTH_MONITOR_TYPE_SHUTDOWN
    )
}

unsafe fn event_loggable(ctx: &HealerContext, hme: &types::HealthEvent) -> bool {
    ctx.log || event_not_actionable(hme.type_)
}

unsafe fn event_repairable(ctx: &HealerContext, hme: &types::HealthEvent) -> bool {
    if event_not_actionable(hme.type_) { return false; }
    ctx.want_repair && hme.type_ == types::XFS_HEALTH_MONITOR_TYPE_SICK
}

unsafe fn open_health_monitor(ctx: &HealerContext, mnt_fd: i32) -> i32 {
    let mut hmo = types::HealthMonitor {
        format: types::XFS_HEALTH_MONITOR_FMT_V0,
        flags: 0,
    };
    if ctx.everything {
        hmo.flags |= types::XFS_HEALTH_MONITOR_VERBOSE;
    }
    libc::ioctl(mnt_fd, types::XFS_IOC_HEALTH_MONITOR, &hmo as *const _)
}

unsafe fn try_capture_fsinfo(ctx: &mut HealerContext) -> bool {
    let mountpoint = ctx.mntpoint.as_ref();
    let mounted = std::ffi::CString::new(mountpoint).unwrap();
    let mut resolved = [0; 4096];
    let rpath_result = unsafe { realpath(
        mounted.as_ptr() as *const _,
        resolved.as_mut_ptr() as *mut _,
    ) };
    if rpath_result.is_null() { return false; }
    let rpath = std::ffi::CStr::from_ptr(rpath_result as *const _);

    let mtab_path = std::ffi::CString::new("/proc/self/mounts").unwrap();
    let mtp = libc::fopen(mtab_path.as_ptr(), b"r".as_ptr() as *const _);
    if mtp.is_null() { return false; }

    let mut found = false;
    let mut mnt = unsafe { getmntent(mtp) };
    while !mnt.is_null() {
        let type_cstr = std::ffi::CStr::from_ptr((mnt as *mut std::ffi::c_void as *const crate::stubs::MockMntEnt).mnt_type);
        if type_cstr.to_bytes() == b"xfs" {
            let dir_cstr = std::ffi::CStr::from_ptr((mnt as *mut std::ffi::c_void as *const crate::stubs::MockMntEnt).mnt_dir);
            let mut dir_resolved = [0; 4096];
            let result = unsafe { realpath(dir_cstr.as_ptr(), dir_resolved.as_mut_ptr() as *mut _) };
            if !result.is_null() {
                let resolved_dir = std::ffi::CStr::from_ptr(result as *const _);
                if resolved_dir == rpath {
                    let fsname_cstr = std::ffi::CStr::from_ptr((mnt as *mut std::ffi::c_void as *const crate::stubs::MockMntEnt).mnt_fsname);
                    ctx.fsname = Some(fsname_cstr.to_string_lossy().into());
                    found = true;
                    break;
                }
            }
        }
        mnt = unsafe { getmntent(mtp) };
    }
    unsafe { endmntent(mtp) };
    found
}

fn healer_nproc(ctx: &HealerContext) -> usize {
    if ctx.foreground {
        unsafe { platform_nproc() as usize }
    } else {
        1
    }
}

unsafe fn want_repair_from_autofsck(ctx: &mut HealerContext) -> i32 {
    let mut valuebuf = [0u8; FSPROP_MAX_VALUELEN];
    let ret = libc::fgetxattr(
        ctx.mnt.fd,
        VFS_FSPROP_AUTOFSCK_NAME.as_ptr() as *const _,
        valuebuf.as_mut_ptr() as *mut _,
        FSPROP_MAX_VALUELEN as libc::size_t,
    );
    if ret < 0 {
        if ctx.has_rmapbt() || ctx.has_parent() {
            ctx.want_repair = false;
        }
        return 0;
    }
    let shval = fsprop_autofsck_read(valuebuf.as_ptr() as *const _);
    match shval {
        FspropAutofsck::None => 0,
        FspropAutofsck::Check => 0,
        FspropAutofsck::Optimize => 0,
        FspropAutofsck::Repair => 1,
        FspropAutofsck::Unset => 0,
    }
}

unsafe fn setup_monitor(ctx: &mut HealerContext) -> i32 {
    let page_size = libc::sysconf(libc::_SC_PAGE_SIZE) as usize;
    let buffer_size = page_size * 2;

    ctx.mnt.fd = libc::open(
        ctx.mntpoint.as_ptr() as *const _,
        libc::O_RDONLY,
    );
    if ctx.mnt.fd < 0 {
        eprintln!("{}: {}", ctx.mntpoint, std::io::Error::last_os_error());
        ctx.mnt.fd = -1;
        return 255;
    }

    if !try_capture_fsinfo(ctx) {
        eprintln!("{}: Not an XFS mount point.", ctx.mntpoint);
        libc::close(ctx.mnt.fd);
        ctx.mnt.fd = -1;
        return 255;
    }

    if ctx.autofsck {
        let wr = want_repair_from_autofsck(ctx);
        if wr == 0 && ctx.mnt.fd >= 0 {
            libc::close(ctx.mnt.fd);
            ctx.mnt.fd = -1;
            return 1;
        }
        ctx.want_repair = wr != 0;
    }

    if ctx.want_repair && !healer_can_repair(ctx) {
        if !ctx.autofsck {
            eprintln!("{}: XFS online repair is not supported, exiting", ctx.mntpoint);
            libc::close(ctx.mnt.fd);
            ctx.mnt.fd = -1;
            return 255;
        }
        eprintln!("{}: XFS online repair is not supported, will report only", ctx.mntpoint);
        ctx.want_repair = false;
    }

    if ctx.want_repair {
        if !ctx.has_rmapbt() {
            eprintln!("{}: XFS online repair is less effective without rmap btrees.", ctx.mntpoint);
        }
        if !ctx.has_parent() {
            eprintln!("{}: XFS online repair is less effective without parent pointers.", ctx.mntpoint);
        }
    }

    if ctx.want_repair || ctx.has_parent() {
        unsafe {
        if ctx.wh.is_none() {
            let wh_result = WeakHandle::alloc(
                ctx.mnt.fd,
                ctx.mntpoint.as_ref(),
                ctx.mnt_id,
                ctx.fsname.as_deref(),
            );
            ctx.wh = wh_result;
        }
    }
    }

    let mon_fd = open_health_monitor(ctx, ctx.mnt.fd);
    if mon_fd < 0 {
        match std::io::Error::last_os_error().raw_os_error() {
            Some(libc::ENOTTY) | Some(libc::EOPNOTSUPP) => {
                eprintln!("{}: XFS health monitoring not supported.", ctx.mntpoint);
                libc::close(ctx.mnt.fd);
                ctx.mnt.fd = -1;
                return 1;
            }
            Some(libc::EEXIST) => {
                eprintln!("{}: XFS health monitoring already running.", ctx.mntpoint);
                libc::close(ctx.mnt.fd);
                ctx.mnt.fd = -1;
                return 255;
            }
            _ => {
                eprintln!("{}: {}", ctx.mntpoint, std::io::Error::last_os_error());
                libc::close(ctx.mnt.fd);
                ctx.mnt.fd = -1;
                return 255;
            }
        }
    }

    libc::close(ctx.mnt.fd);
    ctx.mnt.fd = -1;

    if ctx.support_check {
        libc::close(mon_fd);
        return 0;
    }

    ctx.mon_buf= Some(vec![0u8; buffer_size]);
    eprintln!("Starting monitor for {}", ctx.mntpoint);
    0
}

unsafe fn teardown_monitor(ctx: &mut HealerContext) {
    if ctx.queue_active {
        ctx.event_queue.terminate();
        ctx.event_queue.destroy();
    }
    ctx.mon_buf= None;
    ctx.wh = None;
}

fn usage() -> ! {
    eprintln!("Usage: {} [OPTIONS] mountpoint", progname());
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --debug          Enable debugging messages.");
    eprintln!("  --everything     Capture all events.");
    eprintln!("  --foreground     Process events as soon as possible.");
    eprintln!("  --no-autofsck    Do not use the autofsck fs property to decide to repair.");
    eprintln!("  --quiet          Do not log health events to stdout.");
    eprintln!("  --repair         Repair corrupt metadata found at runtime.");
    eprintln!("  --supported      Check that health monitoring is supported.");
    eprintln!("  -V               Print version.");
    std::process::exit(1);
}

unsafe fn parse_and_run() -> i32 {
    let argv: Vec<String> = std::env::args().collect();
    let mut i = 1;

    let mut ctx = HealerContext::new();

    while i < argv.len() {
        let arg = &argv[i];
        match arg.as_str() {
            "--debug" => ctx.debug = true,
            "--everything" => ctx.everything = true,
            "--foreground" => ctx.foreground = true,
            "--help" => { usage(); }
            "--no-autofsck" => ctx.autofsck = false,
            "--quiet" => ctx.log = false,
            "--repair" => { ctx.want_repair = true; ctx.autofsck = false; }
            "--supported" => ctx.support_check = true,
            "--svcname" => ctx.print_svcname = true,
            "-V" => {
                println!("{} version 7.0.1", argv[0]);
                return 0;
            }
            _ => { usage(); }
        }
        i += 1;
    }

    if i >= argv.len() || argv.len() - i > 1 {
        usage();
    }

    ctx.mntpoint = std::sync::Arc::from(argv[i].as_str());
    ctx.mnt_id = 0;

    if ctx.print_svcname {
        let mut unitname = [0i8; 4096];
        let ret = systemd_path_instance_unit_name(
            XFS_HEALER_SVCNAME.as_ptr() as *const _,
            argv[i].as_ptr() as *const _,
            unitname.as_mut_ptr(),
            unitname.len(),
        );
        if ret != 0 {
            eprintln!("{}: {}", argv[i], std::io::Error::last_os_error());
            return 1;
        }
        let name = std::ffi::CStr::from_ptr(unitname.as_ptr()).to_string_lossy();
        println!("{}", name);
        return 0;
    }

    let ret = setup_monitor(&mut ctx);
    match ret {
        0 => 0,
        1 => 1,
        _ => 255,
    }
}

/// Main entry point (translates from xfs_healer.c:main)
fn main() {
    let ret = unsafe { parse_and_run() };
    if ret != 0 {
        std::process::exit(ret);
    }
    std::process::exit(0);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_not_actionable() {
        assert!(event_not_actionable(types::XFS_HEALTH_MONITOR_TYPE_LOST));
        assert!(event_not_actionable(types::XFS_HEALTH_MONITOR_TYPE_RUNNING));
        assert!(event_not_actionable(types::XFS_HEALTH_MONITOR_TYPE_UNMOUNT));
        assert!(event_not_actionable(types::XFS_HEALTH_MONITOR_TYPE_SHUTDOWN));
        assert!(!event_not_actionable(types::XFS_HEALTH_MONITOR_TYPE_SICK));
    }
    
    #[test]
    fn test_event_repairable() {
        let mut ctx = HealerContext::new();
        ctx.want_repair = true;
        let mut hme = types::HealthEvent {
            version: 0, _pad1: 0, domain: 0, type_: types::XFS_HEALTH_MONITOR_TYPE_SICK,
            size: 0, _pad2: 0, _pad3: [0;11],
        };
        assert!(unsafe { event_repairable(&ctx, &hme) });
        
        hme.type_ = types::XFS_HEALTH_MONITOR_TYPE_LOST;
        assert!(!event_repairable(&ctx, &hme));
        
        ctx.want_repair = false;
        hme.type_ = types::XFS_HEALTH_MONITOR_TYPE_SICK;
        assert!(!event_repairable(&ctx, &hme));
    }

    #[test]
    fn test_hme_prefix() {
        let pfx = HmePrefix::new("/mnt/xfs");
        assert!(!pfx.has_path());
        pfx.clear();
        assert!(!pfx.has_path());
        assert_eq!(pfx.mountpoint(), "/mnt/xfs");
    }

    #[test]
    fn test_repair_outcome_translation() {
        let outcome = from_repair_oflags(types::XFS_SCRUB_OFLAG_CORRUPT);
        assert_eq!(outcome, RepairOutcome::Failed);
        
        let outcome = from_repair_oflags(types::XFS_SCRUB_OFLAG_XFAIL);
        assert_eq!(outcome, RepairOutcome::ProbablyOk);
        
        let outcome = from_repair_oflags(types::XFS_SCRUB_OFLAG_NO_REPAIR_NEEDED);
        assert_eq!(outcome, RepairOutcome::Unnecessary);
        
        let outcome = from_repair_oflags(0);
        assert_eq!(outcome, RepairOutcome::Success);
    }

    #[test]
    fn test_scrub_type_constants() {
        assert_eq!(types::XFS_SCRUB_TYPE_PROBE, 0);
        assert_eq!(types::XFS_SCRUB_TYPE_INODE, 21);
        assert_eq!(types::XFS_SCRUB_TYPE_AGF, 12);
    }

    #[test]
    fn test_domain_constants() {
        assert_eq!(types::XFS_HEALTH_MONITOR_DOMAIN_FS, 0);
        assert_eq!(types::XFS_HEALTH_MONITOR_DOMAIN_AG, 4);
        assert_eq!(types::XFS_HEALTH_MONITOR_DOMAIN_INODE, 21);
    }
}
