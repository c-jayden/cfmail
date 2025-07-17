// 强制停止安装并关闭窗口
#[tauri::command]
pub async fn force_stop_installation(window: tauri::Window) -> Result<(), String> {
    // 这里可以添加清理逻辑
    // 比如停止正在进行的安装进程、清理临时文件等

    // 发送停止信号
    let _ = window.emit("force-stop-installation", ());

    // 延迟一点时间让前端处理停止逻辑
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // 强制关闭窗口
    window.close().map_err(|e| format!("关闭窗口失败: {}", e))?;

    Ok(())
}

// 强制停止卸载并关闭窗口
#[tauri::command]
pub async fn force_stop_uninstallation(window: tauri::Window) -> Result<(), String> {
    // 发送停止信号
    let _ = window.emit("force-stop-uninstallation", ());

    // 延迟一点时间让前端处理停止逻辑
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // 强制关闭窗口
    window.close().map_err(|e| format!("关闭窗口失败: {}", e))?;

    Ok(())
}

// 安全关闭窗口（检查状态）
#[tauri::command]
pub async fn safe_close_window(window: tauri::Window) -> Result<(), String> {
    // 简化实现，直接关闭窗口
    // 状态检查在前端处理
    window.close().map_err(|e| format!("关闭窗口失败: {}", e))?;
    Ok(())
}
