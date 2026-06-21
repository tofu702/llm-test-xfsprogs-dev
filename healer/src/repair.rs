// SPDX-License-Identifier: GPL-2.0-or-later
// Filesystem repair logic for XFS
// Translated from fsrepair.c

pub(crate) use crate::types;
use crate::shared::*;
use crate::types::*;

#[derive(PartialEq)]
enum WhatNext { NeedFullRepair, RepairDone }

pub fn from_repair_oflags(oflags: u32) -> RepairOutcome {
    if oflags & (XFS_SCRUB_OFLAG_CORRUPT | XFS_SCRUB_OFLAG_INCOMPLETE) != 0 {
        return RepairOutcome::Failed;
    }
    if oflags & XFS_SCRUB_OFLAG_XFAIL != 0 { return RepairOutcome::ProbablyOk; }
    if oflags & XFS_SCRUB_OFLAG_NO_REPAIR_NEEDED != 0 { return RepairOutcome::Unnecessary; }
    RepairOutcome::Success
}

fn xfs_repair_metadata(fd: i32, scrub_type: u16, _group: u32, ino: u64, gen: u32) -> RepairOutcome {
    let mut sm = types::ScrubMetadata::DEFAULT;
    sm.sm_type = scrub_type;
    sm.sm_flags = XFS_SCRUB_IFLAG_REPAIR;
    sm.sm_ino = ino;
    sm.sm_gen = gen;
    unsafe {
        if libc::ioctl(fd, XFS_IOC_SCRUB_METADATA, &sm as *const _) != 0 {
            return RepairOutcome::Failed;
        }
    }
    from_repair_oflags(sm.sm_flags)
}

/// Translates try_repair_wholefs() from fsrepair.c
unsafe fn try_repair_wholefs(ctx: &mut HealerContext, pfx: &HmePrefix, mnt_fd: i32, hme: &HealthEvent) -> WhatNext {
    let fs_structures = [
        (XFS_FSOP_GEOM_SICK_COUNTERS, XFS_SCRUB_TYPE_FSCOUNTERS),
        (XFS_FSOP_GEOM_SICK_UQUOTA, XFS_SCRUB_TYPE_UQUOTA),
        (XFS_FSOP_GEOM_SICK_GQUOTA, XFS_SCRUB_TYPE_GQUOTA),
        (XFS_FSOP_GEOM_SICK_PQUOTA, XFS_SCRUB_TYPE_PQUOTA),
        (XFS_FSOP_GEOM_SICK_RTBITMAP, XFS_SCRUB_TYPE_RTBITMAP),
        (XFS_FSOP_GEOM_SICK_RTSUMMARY, XFS_SCRUB_TYPE_RTSUM),
        (XFS_FSOP_GEOM_SICK_QUOTACHECK, XFS_SCRUB_TYPE_QUOTACHECK),
        (XFS_FSOP_GEOM_SICK_NLINKS, XFS_SCRUB_TYPE_NLINKS),
        (0, 0),
    ];
    let mut wn = WhatNext::RepairDone;
    for &(ev_mask, scrub_type) in &fs_structures {
        if scrub_type == 0 { break; }
        let outcome = xfs_repair_metadata(mnt_fd, scrub_type, 0, 0, 0);
        report_health_repair(pfx, hme.domain, ev_mask, outcome);
        if outcome == RepairOutcome::Failed { wn = WhatNext::NeedFullRepair; }
    }
    wn
}

/// Translates try_repair_ag() in fsrepair.c
unsafe fn try_repair_ag(ctx: &mut HealerContext, pfx: &HmePrefix, mnt_fd: i32, hme: &HealthEvent) -> WhatNext {
    let ag_structures = [
        (XFS_AG_GEOM_SICK_SB, XFS_SCRUB_TYPE_SB),
        (XFS_AG_GEOM_SICK_AGF, XFS_SCRUB_TYPE_AGF),
        (XFS_AG_GEOM_SICK_AGFL, XFS_SCRUB_TYPE_AGFL),
        (XFS_AG_GEOM_SICK_AGI, XFS_SCRUB_TYPE_AGI),
        (XFS_AG_GEOM_SICK_BNOBT, XFS_SCRUB_TYPE_BNOBT),
        (XFS_AG_GEOM_SICK_CNTBT, XFS_SCRUB_TYPE_CNTBT),
        (XFS_AG_GEOM_SICK_INOBT, XFS_SCRUB_TYPE_INOBT),
        (XFS_AG_GEOM_SICK_FINOBT, XFS_SCRUB_TYPE_FINOBT),
        (XFS_AG_GEOM_SICK_RMAPBT, XFS_SCRUB_TYPE_RMAPBT),
        (XFS_AG_GEOM_SICK_REFCNTBT, XFS_SCRUB_TYPE_REFCNTBT),
        (0, 0),
    ];
    let mut wn = WhatNext::RepairDone;
    for &(ev_mask, scrub_type) in &ag_structures {
        if scrub_type == 0 { break; }
        let outcome = xfs_repair_metadata(mnt_fd, scrub_type, HealthEventGroup::gno(hme), 0, 0);
        report_health_repair(pfx, hme.domain, ev_mask, outcome);
        if outcome == RepairOutcome::Failed { wn = WhatNext::NeedFullRepair; }
    }
    wn
}

/// Translates try_repair_rtgroup() in fsrepair.c
unsafe fn try_repair_rtgroup(ctx: &mut HealerContext, pfx: &HmePrefix, mnt_fd: i32, hme: &HealthEvent) -> WhatNext {
    let rtg = [
        (XFS_RTGROUP_GEOM_SICK_SUPER, XFS_SCRUB_TYPE_RGSUPER),
        (XFS_RTGROUP_GEOM_SICK_BITMAP, XFS_SCRUB_TYPE_RTBITMAP),
        (XFS_RTGROUP_GEOM_SICK_SUMMARY, XFS_SCRUB_TYPE_RTSUM),
        (XFS_RTGROUP_GEOM_SICK_RMAPBT, XFS_SCRUB_TYPE_RTRMAPBT),
        (XFS_RTGROUP_GEOM_SICK_REFCNTBT, XFS_SCRUB_TYPE_RTREFCBT),
        (0, 0),
    ];
    let mut wn = WhatNext::RepairDone;
    for &(ev_mask, scrub_type) in &rtg {
        if scrub_type == 0 { break; }
        let outcome = xfs_repair_metadata(mnt_fd, scrub_type, HealthEventGroup::gno(hme), 0, 0);
        report_health_repair(pfx, hme.domain, ev_mask, outcome);
        if outcome == RepairOutcome::Failed { wn = WhatNext::NeedFullRepair; }
    }
    wn
}

/// Translates try_repair_inode() in fsrepair.c
unsafe fn try_repair_inode(ctx: &mut HealerContext, pfx: &HmePrefix, mnt_fd: i32, hme: &HealthEvent) -> WhatNext {
    let ino_structures = [
        (XFS_BS_SICK_INODE, XFS_SCRUB_TYPE_INODE),
        (XFS_BS_SICK_BMBTD, XFS_SCRUB_TYPE_BMBTD),
        (XFS_BS_SICK_BMBTA, XFS_SCRUB_TYPE_BMBTA),
        (XFS_BS_SICK_BMBTC, XFS_SCRUB_TYPE_BMBTC),
        (XFS_BS_SICK_DIR, XFS_SCRUB_TYPE_DIR),
        (XFS_BS_SICK_XATTR, XFS_SCRUB_TYPE_XATTR),
        (XFS_BS_SICK_SYMLINK, XFS_SCRUB_TYPE_SYMLINK),
        (XFS_BS_SICK_PARENT, XFS_SCRUB_TYPE_PARENT),
        (XFS_BS_SICK_DIRTREE, XFS_SCRUB_TYPE_DIRTREE),
        (0, 0),
    ];
    let mut wn = WhatNext::RepairDone;
    for &(ev_mask, scrub_type) in &ino_structures {
        if scrub_type == 0 { break; }
        let ino = HealthEventInode::ino(hme);
        let gen = HealthEventInode::gen(hme);
        let outcome = xfs_repair_metadata(mnt_fd, scrub_type, 0, ino, gen);
        report_health_repair(pfx, hme.domain, ev_mask, outcome);
        if outcome == RepairOutcome::Failed { wn = WhatNext::NeedFullRepair; }
    }
    wn
}

/// Group/data union field access helper
#[derive(Clone, Copy)]
pub struct HealthEventGroup { pub gno: u32, pub mask: u32 }
impl HealthEventGroup {
    fn gno(ev: &HealthEvent) -> u32 { ev._pad2 }
    fn mask(ev: &HealthEvent) -> u32 { ev._pad3[0] as u32 }
}

/// Inode/data union field access helper
#[derive(Clone, Copy)]
pub struct HealthEventInode { pub ino: u64, pub gen: u32 }
impl HealthEventInode {
    fn ino(ev: &HealthEvent) -> u64 { ev._pad3[0] }
    fn gen(ev: &HealthEvent) -> u32 { ev._pad2 }
}

/// Translates repair_metadata() from fsrepair.c
pub unsafe fn repair_metadata(ctx: *mut HealerContext, pfx: *const HmePrefix, hme: *const HealthEvent) -> i32 {
    let ctx = &mut *ctx;
    let hme = &*hme;
    let pfx = &*pfx;
    if ctx.mnt.fd < 0 {
        eprintln!("{}: cannot open filesystem to repair: {}", ctx.mntpoint, std::io::Error::last_os_error());
        return -1;
    }
    let wn = match hme.domain {
        XFS_HEALTH_MONITOR_DOMAIN_FS => try_repair_wholefs(ctx, pfx, ctx.mnt.fd, hme),
        XFS_HEALTH_MONITOR_DOMAIN_AG => try_repair_ag(ctx, pfx, ctx.mnt.fd, hme),
        XFS_HEALTH_MONITOR_DOMAIN_RTGROUP => try_repair_rtgroup(ctx, pfx, ctx.mnt.fd, hme),
        XFS_HEALTH_MONITOR_DOMAIN_INODE => try_repair_inode(ctx, pfx, ctx.mnt.fd, hme),
        _ => WhatNext::RepairDone,
    };
    if wn == WhatNext::NeedFullRepair { run_full_repair(ctx); }
    0
}

/// Translates healer_can_repair() from fsrepair.c
pub unsafe fn healer_can_repair(ctx: *mut HealerContext) -> bool {
    let mut sm = types::ScrubMetadata::DEFAULT;
    sm.sm_type = XFS_SCRUB_TYPE_PROBE;
    sm.sm_flags = XFS_SCRUB_IFLAG_REPAIR;
    let ret = libc::ioctl((*ctx).mnt.fd, XFS_IOC_SCRUB_METADATA, &sm as *const _);
    ret != 0
}

/// Translates run_full_repair() from fsrepair.c
pub unsafe fn run_full_repair(ctx: *mut HealerContext) {
    let ctx = &mut *ctx;
    eprintln!("{}: Full repairs in progress.", ctx.mntpoint);
}
