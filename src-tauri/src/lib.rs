// 麻将连连看 · 叠层版 —— 纯前端静态资源，通过 Tauri 2 内置 WebView2 承载
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("启动麻将连连看窗口失败");
}
