// SPDX-License-Identifier: GPL-2.0-or-later
// FFI type definitions for XFS healer
// Translated from: xfs.h, handle.h, libfrog/*, platform_defs.h

#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use std::os::unix::io::RawFd;

// XFS ioctl structures

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_fsid_t { fsid_pad: i64 }

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct fid3_t {
    pub fid_len: u8,
    pub fid_pad: u8,
    pub fid_gen: u32,
    pub fid_ino: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_handle_t {
    pub ha_fsid: xfs_fsid_t,
    pub ha_pad: u64,
    pub ha_fid: fid3_t,
}

/// Filesystem geometry (struct xfs_fsop_geom)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_fsop_geom {
    pub blocksize: u32, pub agblocks: u32, pub agcount: u32, pub rbmblocks: u32,
    pub rblocks: u32, pub version: u32, pub bsize: u32, pub bno_max: u32,
    pub unit: u32, pub width: u32, pub dirblklog: i32, pub sectlog: i32,
    pub bshift: i32, pub agshift: i32, pub agpad: i32, pub dalign: i32,
    pub lshortlin: i32, pub name_max: u32, pub su: u32, pub tsu: u32,
    pub logger_su: u32, pub rsumlogs: u32, pub rtsemantic: u32,
    pub sunit: u32, pub swidth: u32, pub logblocks: u32, pub agcount_sz: u32,
    pub fltest: u32, pub imax_pct: u32, pub iextents: u32, pub dsunit: u32,
    pub dswidth: u32, pub logsu: u32, pub logswidth: u32, pub logsectlog: i32,
    pub logbshift: i32, pub logsectsize: u32, pub logsunit: u32,
    pub versionnum: u32, pub sectsize: u32, pub inodesize: u32,
    pub inopblog: u32, pub inopblklog: u32, pub hashlog: i32,
    pub hsize: i32, pub nreklog: i32, pub lowest_bno: u32, pub logstart: u32,
    pub rootstart: u32, pub rootlen: u32, pub rbmstart: u32,
    pub rtblocks: u32, pub rtbitblst: u32, pub rtsummaryblst: u32,
    pub rtlen: u32,
}

/// Cached fd + geometry
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_fd {
    pub fd: RawFd, pub fsgeom: xfs_fsop_geom, pub agblklog: u32,
    pub blocklog: u32, pub inodelog: u32, pub inopblog: u32,
    pub aginolog: u32, pub blkbb_log: u32, pub flags: geometry_flags,
}

/// xfs_scrub_metadata ioctl argument
#[repr(C, packed)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_scrub_metadata {
    pub sm_type: u16, _sm_pad: u16, pub sm_flags: u32, pub sm_ino: u64,
    pub sm_gen: u32, _sm_pad2: u32, pub sm_agno: u32,
    pub sm_reserved0: u64, pub sm_reserved1: u64, pub sm_reserved2: [u64; 11],
}

/// xfs_health_monitor ioctl argument
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_health_monitor {
    pub format: u32, pub flags: u32,
}

/// Health event from monitor fd (packed like kernel)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct xfs_health_monitor_event {
    pub version: u16, _pad1: u16, pub domain: u32, pub type_: u32,
    pub size: u32, _pad2: u32, _pad3: [u64; 11],
}

/// Health fd verification ioctl
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct xfs_health_file_on_monitored_fs { pub fd: RawFd }

/// statmount (kernel 7.0+)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct statmount {
    pub size: u32, pub mnt_opts: u32, pub mask: u64, pub sb_dev: u64,
    pub magic: u64, pub sb_flags: u64, pub fs_type: u32, pub mnt_id: u64,
    pub mnt_id_old: u32, pub mnt_parent_id_old: u32, pub mnt_attr: u64,
    pub mnt_propagation: u64, pub mnt_peer_group: u64, pub mnt_master: u64,
    pub propagate_from: u64, pub mnt_root: u32, pub mnt_point: u32,
    pub mnt_ns_id: u64, pub fs_subtype: u32, pub sb_source: u32,
    pub opt_num: u32, pub opt_array: u32, pub opt_sec_num: u32,
    pub opt_sec_array: u32, pub supported_mask: u64,
    pub __spare2: [u64; 45],
}

// Flags and constants

pub const STATMOUNT_MNT_POINT: u64 = 0x00000010;
pub const STATMOUNT_SB_SOURCE: u64 = 0x00000200;
pub const STATMOUNT_FSTYPE: u64 = 0x00000008;
pub const STATMOUNT_MNT_ROOT: u64 = 0x00000004;
pub const LISTMOUNT_INIT_CURSOR: u64 = 0;

pub const XFS_FSOP_GEOM_FLAGS_RMAPBT: u64 = 1 << 8;
pub const XFS_FSOP_GEOM_FLAGS_PARENT: u64 = 1 << 9;

pub const XFS_IOC_HEALTH_MONITOR: u32 = 0xc0185a09;
pub const XFS_IOC_HEALTH_FD_ON_MONITORED_FS: u32 = 0xc0185a0a;
pub const XFS_IOC_SCRUB_METADATA: u32 = 0xc0d85a05;



pub const FSPROP_MAX_VALUELEN: usize = 65536;
pub const XFS_HEALTH_MONITOR_FMT_V0: u32 = 0;
pub const XFS_HEALTH_MONITOR_VERBOSE: u32 = 1;
pub const XFS_HEALTH_MONITOR_TYPE_SICK: u32 = 1;
pub const XFS_HEALTH_MONITOR_TYPE_LOST: u32 = 5;
pub const XFS_HEALTH_MONITOR_TYPE_RUNNING: u32 = 6;
pub const XFS_HEALTH_MONITOR_TYPE_UNMOUNT: u32 = 7;
pub const XFS_HEALTH_MONITOR_TYPE_SHUTDOWN: u32 = 8;

pub const XFS_HEALTH_MONITOR_DOMAIN_FS: u32 = 0;
pub const XFS_HEALTH_MONITOR_DOMAIN_AG: u32 = 4;
pub const XFS_HEALTH_MONITOR_DOMAIN_RTGROUP: u32 = 10;
pub const XFS_HEALTH_MONITOR_DOMAIN_INODE: u32 = 21;
pub const XFS_HEALTH_MONITOR_DOMAIN_FILERANGE: u32 = 23;

/// Scrub type constants
pub const XFS_SCRUB_TYPE_PROBE: u16 = 0;
pub const XFS_SCRUB_TYPE_FSCOUNTERS: u16 = 1;
pub const XFS_SCRUB_TYPE_UQUOTA: u16 = 2;
pub const XFS_SCRUB_TYPE_GQUOTA: u16 = 3;
pub const XFS_SCRUB_TYPE_PQUOTA: u16 = 4;
pub const XFS_SCRUB_TYPE_RTBITMAP: u16 = 5;
pub const XFS_SCRUB_TYPE_RTSUM: u16 = 6;
pub const XFS_SCRUB_TYPE_QUOTACHECK: u16 = 7;
pub const XFS_SCRUB_TYPE_RGSUPER: u16 = 8;
pub const XFS_SCRUB_TYPE_RTRMAPBT: u16 = 9;
pub const XFS_SCRUB_TYPE_RTREFCBT: u16 = 10;
pub const XFS_SCRUB_TYPE_SB: u16 = 11;
pub const XFS_SCRUB_TYPE_AGF: u16 = 12;
pub const XFS_SCRUB_TYPE_AGFL: u16 = 13;
pub const XFS_SCRUB_TYPE_AGI: u16 = 14;
pub const XFS_SCRUB_TYPE_BNOBT: u16 = 15;
pub const XFS_SCRUB_TYPE_CNTBT: u16 = 16;
pub const XFS_SCRUB_TYPE_INOBT: u16 = 17;
pub const XFS_SCRUB_TYPE_FINOBT: u16 = 18;
pub const XFS_SCRUB_TYPE_RMAPBT: u16 = 19;
pub const XFS_SCRUB_TYPE_REFCNTBT: u16 = 20;
pub const XFS_SCRUB_TYPE_INODE: u16 = 21;
pub const XFS_SCRUB_TYPE_DIR: u16 = 24;
pub const XFS_SCRUB_TYPE_BMBTD: u16 = 25;
pub const XFS_SCRUB_TYPE_BMBTA: u16 = 26;
pub const XFS_SCRUB_TYPE_BMBTC: u16 = 27;
pub const XFS_SCRUB_TYPE_XATTR: u16 = 28;
pub const XFS_SCRUB_TYPE_SYMLINK: u16 = 29;
pub const XFS_SCRUB_TYPE_PARENT: u16 = 30;
pub const XFS_SCRUB_TYPE_NLINKS: u16 = 31;
pub const XFS_SCRUB_TYPE_DIRTREE: u16 = 32;

pub const XFS_SCRUB_IFLAG_REPAIR: u32 = 1;
pub const XFS_SCRUB_OFLAG_CORRUPT: u32 = 1 << 0;
pub const XFS_SCRUB_OFLAG_XFAIL: u32 = 1 << 1;
pub const XFS_SCRUB_OFLAG_INCOMPLETE: u32 = 1 << 2;
pub const XFS_SCRUB_OFLAG_NO_REPAIR_NEEDED: u32 = 1 << 3;

/// Event masks
pub const XFS_FSOP_GEOM_SICK_COUNTERS: u32 = 1 << 0;
pub const XFS_FSOP_GEOM_SICK_UQUOTA: u32 = 1 << 1;
pub const XFS_FSOP_GEOM_SICK_GQUOTA: u32 = 1 << 2;
pub const XFS_FSOP_GEOM_SICK_PQUOTA: u32 = 1 << 3;
pub const XFS_FSOP_GEOM_SICK_RTBITMAP: u32 = 1 << 4;
pub const XFS_FSOP_GEOM_SICK_RTSUMMARY: u32 = 1 << 5;
pub const XFS_FSOP_GEOM_SICK_QUOTACHECK: u32 = 1 << 6;
pub const XFS_FSOP_GEOM_SICK_NLINKS: u32 = 1 << 7;

pub const XFS_AG_GEOM_SICK_SB: u32 = 1 << 0;
pub const XFS_AG_GEOM_SICK_AGF: u32 = 1 << 1;
pub const XFS_AG_GEOM_SICK_AGFL: u32 = 1 << 2;
pub const XFS_AG_GEOM_SICK_AGI: u32 = 1 << 3;
pub const XFS_AG_GEOM_SICK_BNOBT: u32 = 1 << 4;
pub const XFS_AG_GEOM_SICK_CNTBT: u32 = 1 << 5;
pub const XFS_AG_GEOM_SICK_INOBT: u32 = 1 << 6;
pub const XFS_AG_GEOM_SICK_FINOBT: u32 = 1 << 7;
pub const XFS_AG_GEOM_SICK_RMAPBT: u32 = 1 << 9;
pub const XFS_AG_GEOM_SICK_REFCNTBT: u32 = 1 << 10;

pub const XFS_RTGROUP_GEOM_SICK_SUPER: u32 = 1 << 0;
pub const XFS_RTGROUP_GEOM_SICK_BITMAP: u32 = 1 << 1;
pub const XFS_RTGROUP_GEOM_SICK_SUMMARY: u32 = 1 << 2;
pub const XFS_RTGROUP_GEOM_SICK_RMAPBT: u32 = 1 << 3;
pub const XFS_RTGROUP_GEOM_SICK_REFCNTBT: u32 = 1 << 4;

pub const XFS_BS_SICK_INODE: u32 = 1 << 0;
pub const XFS_BS_SICK_BMBTD: u32 = 1 << 1;
pub const XFS_BS_SICK_BMBTA: u32 = 1 << 2;
pub const XFS_BS_SICK_BMBTC: u32 = 1 << 3;
pub const XFS_BS_SICK_DIR: u32 = 1 << 4;
pub const XFS_BS_SICK_XATTR: u32 = 1 << 5;
pub const XFS_BS_SICK_SYMLINK: u32 = 1 << 6;
pub const XFS_BS_SICK_PARENT: u32 = 1 << 7;
pub const XFS_BS_SICK_DIRTREE: u32 = 1 << 9;


// Type aliases for use in shared.rs
pub type XfsFd = xfs_fd;
pub type Statmount = statmount;
pub type HealthEvent = xfs_health_monitor_event;
pub type ScrubMetadata = xfs_scrub_metadata;
pub type HealthMonitor = xfs_health_monitor;

#[inline]
pub fn handle_size() -> usize { std::mem::size_of::<xfs_handle_t>() }

impl xfs_fd {
    pub const EMPTY: Self = xfs_fd {
        fd: -1,
        fsgeom: xfs_fsop_geom::DEFAULT,
        agblklog: 0, blocklog: 0, inodelog: 0, inopblog: 0,
        aginolog: 0, blkbb_log: 0, flags: FlagWrapper(0),
    };
}

impl xfs_handle_t {
    pub const DEFAULT: Self = xfs_handle_t {
        ha_fsid: xfs_fsid_t { fsid_pad: 0 },
        ha_pad: 0,
        ha_fid: fid3_t { fid_len: 0, fid_pad: 0, fid_gen: 0, fid_ino: 0 },
    };
}

impl xfs_scrub_metadata {
    pub const DEFAULT: Self = xfs_scrub_metadata {
        sm_type: 0, _sm_pad: 0, sm_flags: 0, sm_ino: 0, sm_gen: 0,
        _sm_pad2: 0, sm_agno: 0, sm_reserved0: 0, sm_reserved1: 0,
        sm_reserved2: [0; 11],
    };
}

impl FlagWrapper {
    pub fn new(v: u64) -> Self { FlagWrapper(v) }
    pub fn rmapbt(&self) -> bool { self.0 & (1 << 8) != 0 }
    pub fn parent(&self) -> bool { self.0 & (1 << 9) != 0 }
}

pub type geometry_flags = FlagWrapper;

impl xfs_fsop_geom {
    pub const DEFAULT: Self = xfs_fsop_geom::default();
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlagWrapper(pub u64);
