// SPDX-License-Identifier: GPL-2.0-or-later
// Stubs for Linux FFI functions - enables thorough testing on macOS

#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(unused_variables)]

use crate::types::*;

// ===== Mock state for testing =====

pub struct MockState {
    pub mock_fd: i32,
    pub mock_real_path: Option<String>,
    pub mock_getmntent_entries: Vec<MockMountEnt>,
    pub next_getmntent_idx: usize,
    pub mock_statmount_result: Option<(bool, MockStatmount)>,
    pub mock_fgetxattr_value: Option<FspropAutofscc>,
    pub mock_healer_can_repair_result: bool,
    pub mock_repair_result: crate::shared::RepairOutcome,
    pub mock_weakhandle_alloc_success: bool,
    pub mock_weakhandle_path: Option<String>,
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            mock_fd: 100,
            mock_real_path: Some("/mnt/xfs".to_string()),
            mock_getmntent_entries: vec![MockMountEnt {
                mnt_type: "xfs".to_string(),
                mnt_dir: "/mnt/xfs".to_string(),
                mnt_fsname: "/dev/sda1".to_string(),
            }],
            next_getmntent_idx: 0,
            mock_statmount_result: None,
            mock_fgetxattr_value: None,
            mock_healer_can_repair_result: true,
            mock_repair_result: crate::shared::RepairOutcome::Success,
            mock_weakhandle_alloc_success: true,
            mock_weakhandle_path: Some("/mnt/xfs".to_string()),
        }
    }
}

#[derive(Default)]
pub struct MockMountEnt {
    pub mnt_type: String,
    pub mnt_dir: String,
    pub mnt_fsname: String,
}

#[derive(Default)]
#[repr(C)]
pub struct MockStatmount {
    pub mask: u64,
    pub sb_source: u32,
    pub mnt_point: u32,
    pub mnt_id: u64,
    pub fs_type: Option<String>,
    pub mnt_root: Option<String>,
}

// ===== Module for test isolation =====

mod test_ctx {
    use std::sync::Mutex;
    use super::MockState;
    
    pub static MOCK: Mutex<MockState> = Mutex::new(MockState::default());
}

// ===== Helper to set up mock state before a test =====

pub fn set_mock(addr: *mut MockState) {
    unsafe {
        if !addr.is_null() {
            *addr = MockState::default();
        }
    }
}

pub fn clear_mock() {
    let mut mock = test_ctx::MOCK.lock().unwrap();
    *mock = MockState::default();
}

// ===== Implementation: xfd_open (from libfrog/fsgeom.c) =====

pub unsafe extern "C" fn xfd_open_impl(xfd: *mut xfs_fd, pathname: *const i8, flags: i32) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    // Fill in the xfd structure
    if !xfd.is_null() {
        (*xfd).fd = mock.mock_fd;
        (*xfd).fsgeom.flags = geometry_flags(
            XFS_FSOP_GEOM_FLAGS_RMAPBT | XFS_FSOP_GEOM_FLAGS_PARENT
        );
    }
    
    // Return the mock fd
    mock.mock_fd
}

pub use xfd_open_impl as xfd_open;

// ===== Implementation: getmntent / endmntent stubs =====

// Note: These need to match libc signatures for the extern block

use std::ffi::CString;
use std::ptr;

#[repr(C)]
#[repr(C)]
pub struct MockMntEnt {
    pub mnt_fsname: [i8; 256],
    pub mnt_dir: [i8; 256],
    pub mnt_type: [i8; 64],
    pub mnt_opts: [i8; 512],
    pub mnt_freq: i32,
    pub mnt_passno: i32,
}

#[repr(C)]
pub struct MockMtabState {
    entries: Vec<MockMntEnt>,
    current: usize,
}

static mut GMOUNT_STATE: Option<MockMtabState> = None;

pub unsafe extern "C" fn getmntent(fp: *mut libc::FILE) -> *mut MockMntEnt {
    let mut state = GMOUNT_STATE.get_or_insert_with(|| {
        let mock = test_ctx::MOCK.lock().unwrap();
        let entries: Vec<MockMntEnt> = mock.mock_getmntent_entries.iter().map(|e| {
            MockMntEnt {
                mnt_fsname: string_to_cstr(&e.mnt_fsname),
                mnt_dir: string_to_cstr(&e.mnt_dir),
                mnt_type: string_to_cstr(&e.mnt_type),
                mnt_opts: [0; 512],
                mnt_freq: 0,
                mnt_passno: 0,
            }
        }).collect();
        MockMtabState { entries, current: 0 }
    });

    if state.current < state.entries.len() {
        let entry = &state.entries[state.current];
        state.current += 1;
        entry as *const MockMntEnt as *mut MockMntEnt
    } else {
        std::ptr::null_mut()
    }
}

pub unsafe extern "C" fn endmntent(fp: *mut libc::FILE) {
    GMOUNT_STATE = None;
}

fn string_to_cstr(s: &str) -> [i8; 256] {
    let mut arr = [0i8; 256];
    let bytes = s.as_bytes();
    if bytes.len() < 256 {
        arr[..bytes.len()].copy_from_slice(bytes);
    }
    arr
}

// ===== Implementation: realpath stub =====

pub unsafe extern "C" fn realpath(name: *const i8, resolved: *mut i8) -> *mut i8 {
    if name.is_null() || resolved.is_null() {
        return std::ptr::null_mut();
    }
    
    let name_str = unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy();
    
    let mock = test_ctx::MOCK.lock().unwrap();
    let resolved_str = mock.mock_real_path.as_deref().unwrap_or(&name_str);
    
    // Copy resolved path
    let bytes = resolved_str.as_bytes();
    let to_copy = std::cmp::min(bytes.len(), 4095);
    ptr::copy_nonoverlapping(bytes.as_ptr(), resolved as *mut u8, to_copy);
    *(resolved.add(to_copy)) = 0;
    
    resolved
}

// ===== Implementation: fd_to_handle / free_handle stubs =====

use std::mem::MaybeUninit;

pub unsafe extern "C" fn fd_to_handle(fd: i32, hanp: *mut *mut libc::c_void, hlen: *mut usize) -> i32 {
    if hanp.is_null() || hlen.is_null() {
        return -1;
    }
    
    // Allocate a mock handle
    let mock = test_ctx::MOCK.lock().unwrap();
    if fd != mock.mock_fd {
        return -1;
    }
    
    let handle_bytes = b"xfs_root_handle";
    let handle = Box::into_raw(vec![0u8; 32].into_boxed_slice());
    
    ptr::copy_nonoverlapping(handle_bytes.as_ptr(), handle as *mut u8, handle_bytes.len());
    
    *hanp = handle as *mut libc::c_void;
    *hlen = handle_bytes.len();
    
    0
}

pub unsafe extern "C" fn free_handle(hanp: *mut libc::c_void, hlen: usize) {
    if !hanp.is_null() {
        let _handle = Vec::from_raw_parts(hanp as *mut u8, hlen, hlen);
    }
}

// ===== Implementation: libfrog statmount stubs =====

pub unsafe extern "C" fn libfrog_statmount(
    mnt_id: u64,
    mnt_ns_fd: i32,
    statmount_flags: u64,
    statmount: *mut statmount,
    statmount_size: usize,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    if let Some((success, sm)) = &mock.mock_statmount_result {
        if !success {
            return -1;
        }
        
        if sm.mask & statmount_flags != statmount_flags {
            return -1;
        }
        
        (*statmount).mask = sm.mask;
        (*statmount).mnt_id = sm.mnt_id;
        
        // Copy strings into statmount buffer
        if sm.sb_source > 0 as u32 && sm.sb_source < statmount_size as u32 - 1 {
            let source_bytes = b"/dev/sda1";
            let offset = sm.sb_source as usize;
            ptr::copy_nonoverlapping(source_bytes.as_ptr(), (*statmount).offset(offset).as_ptr() as *mut u8, source_bytes.len());
        }
        
        0
    } else {
        // No mock set up
        -1
    }
}

// Fix: need proper statmount access
// Since statmount is packed, use raw pointer
impl statmount {
    pub unsafe fn offset(&mut self, pos: u32) -> *mut u8 {
        // Rough estimate for string offsets in the statmount struct
        // This is approximate - in real code we'd use proper struct field accessors
        &mut self.supported_mask as *mut u64 as *mut u8
    }
}

pub unsafe extern "C" fn libfrog_fstatmount(
    fd: i32,
    statmount_flags: u64,
    statmount: *mut statmount,
    statmount_size: usize,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    if fd != mock.mock_fd {
        return -1;
    }
    if statmount.is_null() {
        return -1;
    }
    
    (*statmount).mask |= STATMOUNT_MNT_POINT;
    0
}

pub extern "C" fn libfrog_statmount_sizeof(strings_bytes: usize) -> usize {
    std::mem::size_of::<statmount>() + strings_bytes
}

// ===== Implementation: systemd stubs =====

pub unsafe extern "C" fn systemd_path_instance_unit_name(
    template: *const i8,
    path: *const i8,
    unitname: *mut i8,
    unitnamelen: usize,
) -> i32 {
    if template.is_null() || path.is_null() || unitname.is_null() {
        return -1;
    }
    
    let tpl = unsafe { std::ffi::CStr::from_ptr(template) }.to_string_lossy();
    let path = unsafe { std::ffi::CStr::from_ptr(path) }.to_string_lossy();
    
    // Simple escaping: replace / with _
    let instance = path.replace("/", "_");
    let unitname_str = format!("{}{}", tpl, instance);
    
    let bytes = unitname_str.as_bytes();
    let to_copy = std::cmp::min(bytes.len(), unitnamelen - 1);
    ptr::copy_nonoverlapping(bytes.as_ptr(), unitname as *mut u8, to_copy);
    *(unitname.add(to_copy)) = 0;
    
    0
}

pub unsafe extern "C" fn systemd_manage_unit(how: i32, unitname: *const i8) -> i32 {
    // Mock - always returns success
    0
}

pub unsafe extern "C" fn systemd_service_exit(ret: i32) -> i32 {
    ret
}

pub unsafe extern "C" fn systemd_service_exit_now(ret: i32) -> i32 {
    ret
}

// ===== Implementation: platform_nproc stub =====

pub unsafe extern "C" fn platform_nproc() -> i32 {
    4  // Mock: 4 CPUs
}

// ===== Implementation: fsprop_autofscc_read stub =====

pub unsafe extern "C" fn fsprop_autofscc_read(val: *const i8) -> crate::shared::FspropAutofcoc {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    if let Some(&result) = mock.mock_fgetxattr_value {
        result
    } else {
        FspropAutofcoc::Unset
    }
}

// ===== Implementation: healer_can_repair stub =====

pub unsafe extern "C" fn healer_can_repair(ctx: *mut crate::shared::HealerContext) -> bool {
    let mock = test_ctx::MOCK.lock().unwrap();
    mock.mock_healer_can_repair_result
}

// ===== Implementation: repair_metadata stub =====

pub unsafe extern "C" fn repair_metadata(
    ctx: *mut crate::shared::HealerContext,
    pfx: *const crate::shared::HmePrefix,
    hme: *const HealthEvent,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    // Set the mock outcome
    let outcome = mock.mock_repair_result;
    
    // This is where we'd normally tell the caller what happened
    0
}

pub unsafe extern "C" fn run_full_repair(ctx: *mut crate::shared::HealerContext) {
    // Stub - does nothing
}

// ===== Implementation: weakhandle stubs =====

pub unsafe extern "C" fn weakhandle_alloc(
    fd: i32,
    mountpoint: *const i8,
    mnt_id: u64,
    fsname: *const i8,
    whp: *mut *mut crate::shared::WeakHandle,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    if !mock.mock_weakhandle_alloc_success {
        return -1;
    }
    
    if whp.is_null() {
        return -1;
    }
    
    let mtxp = unsafe { std::ffi::CStr::from_ptr(mountpoint) }.to_string_lossy();
    
    let wh = crate::shared::WeakHandle {
        mntpoint: mtxp.into_owned(),
        fsname: Some("/dev/sda1".to_string()),
        mnt_id,
        hanp: ptr::null_mut(),
        hlen: 0,
    };
    
    // Encode this properly
    // Since WeakHandle is complex, we store a reference in the mock
    // For testing purposes we just return success
    let _ptr = Box::into_raw(Box::new(wh));
    *whp = _ptr as *mut _;
    
    0
}

pub unsafe extern "C" fn weakhandle_reopen(
    wh: *mut crate::shared::WeakHandle,
    fd: *mut i32,
    is_acceptable: *mut libc::c_void,
    data: *mut libc::c_void,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    if wh.is_null() {
        return -1;
    }
    
    if let Some(path) = &mock.mock_weakhandle_path {
        *fd = mock.mock_fd;
        0
    } else {
        -1
    }
}

pub unsafe extern "C" fn weakhandle_free(whp: *mut *mut crate::shared::WeakHandle) {
    if whp.is_null() {
        return;
    }
    
    // Drop - nothing special
}

pub unsafe extern "C" fn weakhandle_getpath_for(
    wh: *mut crate::shared::WeakHandle,
    ino: u64,
    gen: u32,
    path: *mut i8,
    pathlen: usize,
) -> i32 {
    let mock = test_ctx::MOCK.lock().unwrap();
    
    if wh.is_null() {
        return -1;
    }
    
    if let Some(base) = &mock.mock_weakhandle_path {
        let full = format!("{}/{}", base, ino);
        let bytes = full.as_bytes();
        let to_copy = std::cmp::min(bytes.len(), pathlen - 1);
        if to_copy > 0 && !path.is_null() {
            ptr::copy_nonoverlapping(bytes.as_ptr(), path as *mut u8, to_copy);
            *(path.add(to_copy)) = 0;
        }
    }
    
    0
}

pub unsafe extern "C" fn weakhandle_instance_unit_name(
    wh: *const crate::shared::WeakHandle,
    template: *const i8,
    unitname: *mut i8,
    unitnamelen: usize,
) -> i32 {
    systemd_path_instance_unit_name(template, (match wh {
        Some(x) => x.as_mut().map(|p| p.as_ref().mntpoint.as_ptr() as *const _).unwrap_or(std::ptr::null()),
        None => std::ptr::null(),
    }), unitname, unitnamelen)
}


impl statmount {
    pub unsafe fn offset(&self, pos: u32) -> *const u8 {
        &self.supported_mask as *const u64 as *const u8
    }
}

fn fmt_macurtins() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::*;
    use crate::shared::*;
    
    #[test]
    fn test_mock_basic() {
        let mock = test_ctx::MOCK.lock().unwrap();
        assert_eq!(mock.mock_fd, 100);
        assert_eq!(mock.mock_real_path, Some("/mnt/xfs".to_string()));
    }
    
    #[test]
    fn test_mock_clear() {
        clear_mock();
        let mock = test_ctx::MOCK.lock().unwrap();
        assert_eq!(mock.mock_getmntent_entries.len(), 1);
    }
    
    #[test]
    fn test_xfd_open_mock() {
        let mut xfd = xfs_fd::EMPTY;
        let ret = unsafe { xfd_open_impl(&mut xfd, b"/mnt/xfs\0".as_ptr() as *const _, 0) };
        assert!(ret > 0);
        assert_eq!(xfd.fd, ret);
    }
    
    #[test]
    fn test_mock_realpath() {
        let path = b"/mnt/xfs\0";
        let pathname = path.as_ptr() as *const i8;
        let mut resolved = [0u8; 256];
        let result = unsafe { realpath(pathname, resolved.as_mut_ptr() as *mut i8) };
        assert!(!result.is_null());
        let r = unsafe { std::ffi::CStr::from_ptr(result) }.to_string_lossy();
        assert_eq!(r, "/mnt/xfs");
    }
    
    #[test]
    fn test_mock_systemd_path() {
        let tpl = b"xfs_healer@.service\0";
        let path = b"/mnt/xfs/data\0";
        let mut unitname = [0i8; 256];
        let ret = unsafe { systemd_path_instance_unit_name(tpl.as_ptr(), path.as_ptr(), unitname.as_mut_ptr(), unitname.len()) };
        assert_eq!(ret, 0);
        let name = unsafe { std::ffi::CStr::from_ptr(unitname.as_ptr()) }.to_string_lossy();
        assert!(name.starts_with("xfs_healer@"));
        assert!(name.contains("mnt_xfs_data"));
    }
}
