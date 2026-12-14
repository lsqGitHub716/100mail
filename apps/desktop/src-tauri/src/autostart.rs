//! 开机启动（设置 → 通用 →「开机时打开 100mail」）。
//! 开关状态以系统为准（macOS LaunchAgent / Windows 注册表 Run 项），不另存到设置里，
//! 这样用户在系统设置里关掉后，百邮里显示的也是关。

use tauri_plugin_autostart::ManagerExt;

/// 开机启动时系统带上的参数，用来区分「用户手动打开」和「开机自动打开」。
pub const ARG: &str = "--autostart";

/// 本次是不是开机自动启动的。
pub fn launched_at_login() -> bool {
    std::env::args().any(|a| a == ARG)
}

#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<bool, String> {
    let m = app.autolaunch();
    let r = if enabled { m.enable() } else { m.disable() };
    if let Err(e) = r {
        tracing::warn!("设置开机启动失败（{enabled}）：{e}");
        return Err(e.to_string());
    }
    let now = m.is_enabled().map_err(|e| e.to_string())?;
    tracing::info!("开机启动：{now}");
    Ok(now)
}
