use std::mem;
use std::ffi::*;
use widestring::U16CString;
use windows::{
    core::{
        BOOL, 
        PCSTR, 
        PCWSTR, 
        PWSTR, 
        Param, 
        Result,
    },
    Win32::{
        System::Threading::{
            PROCESS_CREATION_FLAGS, 
            PROCESS_INFORMATION, 
            STARTUPINFOW,
            DETACHED_PROCESS,
            CREATE_BREAKAWAY_FROM_JOB,
            CREATE_NEW_PROCESS_GROUP,
        },
        Security::SECURITY_ATTRIBUTES,
        UI::WindowsAndMessaging::{
            MessageBoxW,
            MB_OK,
            MB_ICONERROR,
        },
        Globalization::{
            WideCharToMultiByte,
            CP_ACP
        },
    }
};

fn u16cstring_to_cstring(input: U16CString) -> CString {
    unsafe {
        let size = WideCharToMultiByte(
            CP_ACP,
            0,
            input.as_slice(),
            None,
            PCSTR::null(),
            None
        );

        let mut output = vec![0u8; size as usize];

        WideCharToMultiByte(
            CP_ACP,
            0,
            input.as_slice(),
            Some(&mut output),
            None,
            None,
        );

        CString::from_vec_with_nul_unchecked(output)
    }
}

pub fn create_process_with_dlls(
    command: &mut U16CString,
    work_dir: U16CString,
    dlls: Vec<U16CString>,
) -> Option<PROCESS_INFORMATION> {
    unsafe {
        let mut si = STARTUPINFOW::default();
        si.cb = size_of_val(&si) as u32;
        let mut pi = PROCESS_INFORMATION::default();

        let command_ptr = PWSTR(command.as_mut_ptr());

        let work_dir_ptr = PCWSTR(work_dir.as_ptr());

        let good_dlls: Vec<CString> = dlls
            .iter()
            .map(|dll| u16cstring_to_cstring(dll.clone()))
            .collect();

        let dlls_ptr: Vec<PCSTR> = good_dlls
            .iter()
            .map(|dll| PCSTR(dll.as_ptr() as *const u8))
            .collect();

        let result = DetourCreateProcessWithDllsW(
            PCWSTR::null(), 
            Some(command_ptr), 
            None, 
            None, 
            false, 
            DETACHED_PROCESS | CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP, 
            None, 
            work_dir_ptr,
            &mut si, 
            &mut pi, 
            dlls_ptr.len() as u32, 
            dlls_ptr.as_ptr(), 
            0 as _ 
        );

        if let Err(e) = result {
            let text = U16CString::from_str(format!("{}({})", e.message(), e.code())).unwrap();
            MessageBoxW(
                None,
                PCWSTR(text.as_ptr()),
                PCWSTR::null(),
                MB_ICONERROR | MB_OK
            );

            None
        } else {
            Some(pi)
        }
    }
}

#[inline]
#[allow(non_snake_case)]
pub unsafe fn DetourCreateProcessWithDllsW<P0, P7>(
    lpApplicationName: P0, 
    lpCommandLine: Option<PWSTR>, 
    lpProcessAttributes: Option<*const SECURITY_ATTRIBUTES>, 
    lpThreadAttributes: Option<*const SECURITY_ATTRIBUTES>, 
    bInheritHandles: bool, 
    dwCreationFlags: PROCESS_CREATION_FLAGS, 
    lpEnvironment: Option<*const core::ffi::c_void>, 
    lpCurrentDirectory: P7, 
    lpStartupInfo: *const STARTUPINFOW, 
    lpProcessInformation: *mut PROCESS_INFORMATION,
    nDlls: u32,
    rlpDlls: *const PCSTR,
    pfCreateProcessW: *const c_void,
) -> Result<()>
where
    P0: Param<PCWSTR>,
    P7: Param<PCWSTR>,
{
    unsafe extern "system" {
        unsafe fn DetourCreateProcessWithDllsW(
            lpApplicationName: PCWSTR,
            lpCommandLine: PWSTR,
            lpProcessAttributes: *const SECURITY_ATTRIBUTES,
            lpThreadAttributes: *const SECURITY_ATTRIBUTES,
            bInheritHandles: BOOL,
            dwCreationFlags: PROCESS_CREATION_FLAGS,
            lpEnvironment: *const c_void,
            lpCurrentDirectory: PCWSTR,
            lpStartupInfo: *const STARTUPINFOW,
            lpProcessInformation: *mut PROCESS_INFORMATION,
            nDlls: u32,
            rlpDlls: *const PCSTR,
            pfCreateProcessW: *const c_void,
        ) -> BOOL;
    }

    unsafe {
        DetourCreateProcessWithDllsW(
            lpApplicationName.param().abi(),
            lpCommandLine.unwrap_or(mem::zeroed()) as _,
            lpProcessAttributes.unwrap_or(mem::zeroed()) as _,
            lpThreadAttributes.unwrap_or(mem::zeroed()) as _,
            bInheritHandles.into(),
            dwCreationFlags,
            lpEnvironment.unwrap_or(mem::zeroed()) as _,
            lpCurrentDirectory.param().abi(),
            lpStartupInfo,
            lpProcessInformation as _,
            nDlls,
            rlpDlls,
            pfCreateProcessW,
        ).ok()
    }
}
