use std::path::PathBuf;

#[cfg(windows)]
use winapi;

// 检查是否有管理员权限
#[tauri::command]
pub fn check_admin_privileges() -> bool {
    #[cfg(windows)]
    {
        use std::ptr;

        unsafe {
            let mut token_handle: winapi::um::winnt::HANDLE = ptr::null_mut();

            // 获取当前进程的访问令牌
            if winapi::um::processthreadsapi::OpenProcessToken(
                winapi::um::processthreadsapi::GetCurrentProcess(),
                winapi::um::winnt::TOKEN_QUERY,
                &mut token_handle,
            ) == 0
            {
                return false;
            }

            // 检查是否为管理员
            let mut elevation: winapi::um::winnt::TOKEN_ELEVATION = std::mem::zeroed();
            let mut return_length = 0u32;

            let result = winapi::um::securitybaseapi::GetTokenInformation(
                token_handle,
                winapi::um::winnt::TokenElevation,
                &mut elevation as *mut _ as *mut winapi::ctypes::c_void,
                std::mem::size_of::<winapi::um::winnt::TOKEN_ELEVATION>() as u32,
                &mut return_length,
            );

            winapi::um::handleapi::CloseHandle(token_handle);

            result != 0 && elevation.TokenIsElevated != 0
        }
    }

    #[cfg(not(windows))]
    {
        // 对于非 Windows 系统，检查是否为 root 用户
        unsafe { libc::geteuid() == 0 }
    }
}

// 获取磁盘空间信息 - 改进版，支持不存在的路径
#[tauri::command]
pub fn get_disk_space(path: String) -> Result<(u64, u64), String> {
    let path_buf = PathBuf::from(&path);

    // 找到最近的存在的父目录来获取磁盘空间
    let mut current_path = path_buf.as_path();
    while !current_path.exists() {
        if let Some(parent) = current_path.parent() {
            current_path = parent;
        } else {
            // 如果找不到任何存在的父目录，尝试使用根目录
            #[cfg(windows)]
            {
                if let Some(root) = path_buf.ancestors().last() {
                    current_path = root;
                    break;
                }
            }
            return Err("无法找到有效的磁盘路径".to_string());
        }
    }

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let path_str = current_path.to_string_lossy();
        let path_wide: Vec<u16> = OsStr::new(&*path_str)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut free_bytes: u64 = 0;
        let mut total_bytes: u64 = 0;

        unsafe {
            if winapi::um::fileapi::GetDiskFreeSpaceExW(
                path_wide.as_ptr(),
                &mut free_bytes as *mut u64 as *mut winapi::um::winnt::ULARGE_INTEGER,
                &mut total_bytes as *mut u64 as *mut winapi::um::winnt::ULARGE_INTEGER,
                std::ptr::null_mut(),
            ) != 0
            {
                Ok((free_bytes, total_bytes))
            } else {
                Err("无法获取磁盘空间信息".to_string())
            }
        }
    }

    #[cfg(not(windows))]
    {
        // 对于非 Windows 系统，返回模拟数据
        Ok((1024 * 1024 * 1024 * 10, 1024 * 1024 * 1024 * 100)) // 10GB free, 100GB total
    }
}
