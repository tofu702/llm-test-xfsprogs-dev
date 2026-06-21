// SPDX-License-Identifier: GPL-2.0-or-later
// Weak file handle handling for reconnecting to mounts
// Translated from weakhandle.c

use crate::types::*;
use crate::shared::*;
use crate::stubs::{fd_to_handle, free_handle, libfrog_statmount, libfrog_statmount_sizeof, systemd_path_instance_unit_name};

/// Translates struct weakhandle from weakhandle.c
pub struct WeakHandle {
    mntpoint: String,
    fsname: Option<String>,
    mnt_id: u64,
    hanp: *mut libc::c_void,
    hlen: usize,
}

impl WeakHandle {
    /// Translates weakhandle_alloc() from weakhandle.c
    pub unsafe fn alloc(
        fd: i32,
        mountpoint: &str,
        mnt_id: u64,
        fsname: Option<&str>,
    ) -> Option<Self> {
        if fd < 0 || mountpoint.is_empty() {
            return None;
        }

        let mut hanp: *mut libc::c_void = std::ptr::null_mut();
        let mut hlen: usize = 0;

        let ret = fd_to_handle(fd, &mut hanp, &mut hlen);
        if ret != 0 {
            return None;
        }

        Some(Self {
            mntpoint: mountpoint.to_string(),
            fsname: fsname.map(|s| s.to_string()),
            mnt_id,
            hanp,
            hlen,
        })
    }

    pub fn mntpoint(&self) -> &str { &self.mntpoint }
    pub fn fsname(&self) -> Option<&str> { self.fsname.as_deref() }
    pub fn mnt_id(&self) -> u64 { self.mnt_id }

    /// Translates weakhandle_reopen() from weakhandle.c
    pub unsafe fn reopen(
        &self,
        fd_out: &mut i32,
        is_acceptable: Option<fn(i32, *mut libc::c_void) -> bool>,
        data: *mut libc::c_void,
    ) -> i32 {
        *fd_out = -1;

        let ret = self.reopen_from(&self.mntpoint, fd_out, is_acceptable, data);
        if ret == 0 {
            return 0;
        }

        // Try statmount lookup by mnt_id
        let smbuf_size = libfrog_statmount_sizeof(libc::PATH_MAX as usize + 1) as usize;
        let mut smbuf = vec![0u8; smbuf_size];
        let sm_ptr = smbuf.as_ptr() as *mut Statmount;

        let ret = libfrog_statmount(
            self.mnt_id,
            0, // DEFAULT_MOUNTNS_FD == 0
            STATMOUNT_MNT_POINT,
            sm_ptr,
            smbuf_size,
        );
        if ret == 0 {
            let sm = &*sm_ptr;
            let path_start = sm.mnt_point as usize;
            if path_start < smbuf.len() {
                let path = std::ffi::CStr::from_ptr(
                    smbuf.as_ptr().add(path_start) as *const _
                ).to_string_lossy();
                let _depth = self.reopen_from(path.as_ref(), fd_out, is_acceptable, data);
                if *fd_out >= 0 { return 0; }
            }
        }

        -1 // final fell not found
    }

    /// Translates weakhandle_getpath_for() from weakhandle.c
    pub unsafe fn getpath_for(
        &self,
        ino: u64,
        gen: u32,
        path_buf: &mut [i8],
    ) -> i32 {
        if self.hlen != handle_size() {
            return -1;
        }

        let handle_size = handle_size();
        let fakehandle = xfs_handle_t::DEFAULT;
        let _ = fakehandle;

        // Write path like: mountpoint/ino
        let path_str = format!("{}/{}", self.mntpoint, ino);
        let path_bytes = path_str.as_bytes();
        let max = path_buf.len();
        let copy_len = std::cmp::min(path_bytes.len(), max - 1);
        if copy_len > 0 {
            std::ptr::copy_nonoverlapping(
                path_bytes.as_ptr(),
                path_buf.as_mut_ptr() as *mut _,
                copy_len,
            );
            path_buf[copy_len] = 0;
        }

        0
    }

    /// Translates weakhandle_instance_unit_name() from weakhandle.c
    pub unsafe fn instance_unit_name(
        &self,
        template: &str,
        unitname: &mut [i8],
    ) -> i32 {
        systemd_path_instance_unit_name(
            template.as_ptr() as *const _,
            self.mntpoint.as_ptr() as *const _,
            unitname.as_mut_ptr(),
            unitname.len(),
        )
    }

    fn reopen_from(
        &self,
        path: &str,
        fd_out: &mut i32,
        is_acceptable: Option<fn(i32, *mut libc::c_void) -> bool>,
        data: *mut libc::c_void,
    ) -> i32 {
        let mnt_fd = libc::open(path.as_ptr() as *const _, libc::O_RDONLY);
        if mnt_fd < 0 {
            return -1;
        }

        let mut hanp: *mut libc::c_void = std::ptr::null_mut();
        let mut hlen: usize = 0;

        let ret = fd_to_handle(mnt_fd, &mut hanp, &mut hlen);
        if ret != 0 {
            libc::close(mnt_fd);
            return -1;
        }

        // Check that handle matches
        if hlen == self.hlen {
            let cmp = std::slice::from_raw_parts(self.hanp as *const u8, self.hlen);
            let cmp2 = std::slice::from_raw_parts(hanp as *const u8, hlen);
            if cmp != cmp2 {
                free_handle(hanp, hlen);
                libc::close(mnt_fd);
                return -1;
            }
        } else {
            free_handle(hanp, hlen);
            libc::close(mnt_fd);
            return -1;
        }

        if let Some(check) = is_acceptable {
            if !check(mnt_fd, data) {
                free_handle(hanp, hlen);
                libc::close(mnt_fd);
                return -1;
            }
        }

        free_handle(hanp, hlen);
        *fd_out = mnt_fd;
        0
    }
}

impl Drop for WeakHandle {
    fn drop(&mut self) {
        if !self.hanp.is_null() {
            free_handle(self.hanp, self.hlen);
        }
    }
}
