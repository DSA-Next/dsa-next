//! ```cargo
//! [package]
//! edition = "2021"
//! version = "1.2.0"
//! [dependencies]
//! eframe = { version = "0.31.1", default-features = false, features = ["glow", "default_fonts"] }
//! png = "0.18"
//! serde_json = "1"
//! ```
//!
//! SPDX-License-Identifier: GPL-3.0-or-later
//! DSA Next — Android 17 environment with the NectarLink Hive theme.
//!
//! Visual language follows NectarLink (GPL-3.0-or-later): Wax / Comb Hive
//! palette, living honeycomb backdrop, Windows system fonts (Segoe UI + Consolas). Nothing else.

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
#[allow(non_snake_case, dead_code, unused_variables, clippy::all)]
mod win32_stub {
    use std::ffi::c_void;
    pub unsafe extern "system" fn AttachThreadInput(attach: u32, attach_to: u32, on: i32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn BCryptCloseAlgorithmProvider(h_algorithm: *mut c_void, dw_flags: u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn BCryptImportKeyPair(
                h_algorithm: *mut c_void,
                h_import_key: *mut c_void,
                psz_blob_type: *const u16,
                ph_key: *mut *mut c_void,
                pb_input: *const u8,
                cb_input: u32,
                dw_flags: u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn BCryptOpenAlgorithmProvider(
                ph_algorithm: *mut *mut c_void,
                psz_algorithm: *const u16,
                psz_implementation: *const u16,
                dw_flags: u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn BCryptVerifySignature(
                h_key: *mut c_void,
                p_padding_info: *const c_void,
                pb_hash: *const u8,
                cb_hash: u32,
                pb_signature: *const u8,
                cb_signature: u32,
                dw_flags: u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn BringWindowToTop(hwnd: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ChangeServiceConfigW(
            hService: *mut c_void,
            dwServiceType: u32,
            dwStartType: u32,
            dwErrorControl: u32,
            lpBinaryPathName: *const u16,
            lpLoadOrderGroup: *const u16,
            lpdwTagId: *mut u32,
            lpDependencies: *const u16,
            lpServiceStartName: *const u16,
            lpPassword: *const u16,
            lpDisplayName: *const u16,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CloseHandle(h: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CloseServiceHandle(hSCObject: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CoUninitialize() { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ControlService(
            hService: *mut c_void,
            dwControl: u32,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            StringSecurityDescriptor: *const u16,
            StringSDRevision: u32,
            SecurityDescriptor: *mut *mut c_void,
            SecurityDescriptorSize: *mut u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CreateMutexW(attrs: *const c_void, owner: i32, name: *const u16) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn CreateServiceW(
            hSCManager: *mut c_void,
            lpServiceName: *const u16,
            lpDisplayName: *const u16,
            dwDesiredAccess: u32,
            dwServiceType: u32,
            dwStartType: u32,
            dwErrorControl: u32,
            lpBinaryPathName: *const u16,
            lpLoadOrderGroup: *const u16,
            lpdwTagId: *mut u32,
            lpDependencies: *const u16,
            lpServiceStartName: *const u16,
            lpPassword: *const u16,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetCurrentProcess() -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetCurrentThreadId() -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetCursorPos(point: *mut Point) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetForegroundWindow() -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetLastError() -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetModuleHandleW(name: *const u16) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetSystemMetrics(index: i32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetTokenInformation(
            token: *mut c_void,
            class: u32,
            info: *mut c_void,
            len: u32,
            ret_len: *mut u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn IsIconic(hwnd: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn IsWindowVisible(hwnd: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn LoadImageW(
            hinst: *mut c_void,
            name: *const u16,
            typ: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn LocalFree(h: *mut c_void) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn MFCreateAttributes(out: *mut *mut c_void, initial: u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn MFCreateMediaType(out: *mut *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn MFCreateSourceReaderFromURL(
            url: *const u16,
            attrs: *mut c_void,
            out: *mut *mut c_void,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn MFShutdown() -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn MFStartup(version: u32, flags: u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn OpenSCManagerW(
            lpMachineName: *const u16,
            lpDatabaseName: *const u16,
            dwDesiredAccess: u32,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn OpenServiceW(
            hSCManager: *mut c_void,
            lpServiceName: *const u16,
            dwDesiredAccess: u32,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn QueryServiceConfigW(
            hService: *mut c_void,
            lpServiceConfig: *mut c_void,
            cbBufSize: u32,
            pcbBytesNeeded: *mut u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn QueryServiceStatus(
            hService: *mut c_void,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegCloseKey(hkey: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegCreateKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            reserved: u32,
            class: *mut u16,
            options: u32,
            sam: u32,
            security: *const c_void,
            result: *mut *mut c_void,
            disposition: *mut u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegDeleteValueW(hkey: *mut c_void, value: *const u16) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegEnumKeyExW(
            hkey: *mut c_void,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_len: *mut u32,
            last_write: *mut c_void,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegEnumValueW(
                hkey: *mut c_void,
                index: u32,
                name: *mut u16,
                name_len: *mut u32,
                reserved: *const u32,
                typ: *mut u32,
                data: *mut u8,
                data_len: *mut u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegOpenKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            options: u32,
            sam: u32,
            result: *mut *mut c_void,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegQueryValueExW(
            hkey: *mut c_void,
            name: *const u16,
            reserved: *mut u32,
            typ: *mut u32,
            data: *mut u8,
            cb: *mut u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegSetValueExW(
            hkey: *mut c_void,
            value: *const u16,
            reserved: u32,
            vtype: u32,
            data: *const u8,
            data_size: u32,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RegisterServiceCtrlHandlerExW(
            lpServiceName: *const u16,
            lpHandlerProc: Option<
                extern "system" fn(u32, u32, *mut c_void, *mut c_void) -> u32,
            >,
            lpContext: *mut c_void,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RmEndSession(session: u32) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RmGetList(
            session: u32,
            needed: *mut u32,
            count: *mut u32,
            info: *mut RmProcessInfo,
            reboot_reasons: *mut u32,
        ) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RmRegisterResources(
            session: u32,
            n_files: u32,
            files: *const *const u16,
            n_apps: u32,
            apps: *const c_void,
            n_services: u32,
            services: *const c_void,
        ) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn RmStartSession(session: *mut u32, flags: u32, key: *mut u16) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ScreenToClient(hwnd: *mut c_void, point: *mut Point) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn SetClassLongPtrW(hwnd: *mut c_void, index: i32, value: isize) -> isize { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn SetForegroundWindow(hwnd: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn SetServiceObjectSecurity(
            hService: *mut c_void,
            dwSecurityInformation: u32,
            lpSecurityDescriptor: *mut c_void,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn SetServiceStatus(
            hServiceStatus: *mut c_void,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ShellExecuteW(
            hwnd: *mut c_void,
            op: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn StartServiceCtrlDispatcherW(
            lpServiceStartTable: *const ServiceTableEntryW,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn StartServiceW(
            hService: *mut c_void,
            dwNumServiceArgs: u32,
            lpServiceArgVectors: *const *const u16,
        ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn TerminateProcess(handle: *mut c_void, code: u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WaitForSingleObject(handle: *mut c_void, millis: u32) -> u32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpCloseHandle(handle: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpConnect(
                session: *mut c_void,
                host: *const u16,
                port: u16,
                reserved: u32,
            ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpOpen(
                agent: *const u16,
                access_type: u32,
                proxy: *const u16,
                bypass: *const u16,
                flags: u32,
            ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpOpenRequest(
                connect: *mut c_void,
                verb: *const u16,
                object: *const u16,
                version: *const u16,
                referrer: *const u16,
                accept_types: *const *const u16,
                flags: u32,
            ) -> *mut c_void { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpQueryDataAvailable(request: *mut c_void, bytes: *mut u32) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpQueryHeaders(
                request: *mut c_void,
                info_level: u32,
                name: *const u16,
                buffer: *mut c_void,
                buffer_len: *mut u32,
                index: *mut u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpReadData(
                request: *mut c_void,
                buffer: *mut c_void,
                bytes_to_read: u32,
                bytes_read: *mut u32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpReceiveResponse(request: *mut c_void, reserved: *mut c_void) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpSendRequest(
                request: *mut c_void,
                headers: *const u16,
                headers_len: u32,
                optional: *mut c_void,
                optional_len: u32,
                total_len: u32,
                context: usize,
            ) -> i32 { unsafe { std::mem::zeroed() } }
    pub unsafe extern "system" fn WinHttpSetTimeouts(
                session: *mut c_void,
                resolve: i32,
                connect: i32,
                send: i32,
                receive: i32,
            ) -> i32 { unsafe { std::mem::zeroed() } }
}


// Cross-platform JSON state/IPC shared with dsawindowui.rs (registry mirrored
// on Windows for compatibility). Works under rust-script and Cargo.
#[allow(dead_code)]
mod dsa_state {
    //! Cross-platform DSA Next state / IPC store shared by `dsasettingui.rs` and
    //! `dsawindowui.rs`, included into each single-file UI with
    //! `#[path = "dsa_state.rs"] mod dsa_state;` (works under `rust-script` and Cargo).
    //!
    //! The Windows registry (`HKCU\Software\DSA Next`) is mirrored for compatibility
    //! with installed DSA components, but the authoritative store is a single JSON
    //! file inside the DSA Next install directory — no `C:\ProgramData\DSA` split:
    //!   Windows : C:\Program Files\DSA Next\dsa-next-state.json
    //!   macOS   : /Applications/DSA Next/dsa-next-state.json
    //!   Linux   : /opt/DSA Next/dsa-next-state.json
    //! Override with `DSA_NEXT_HOME`; otherwise the directory of the running EXE is
    //! used, so `--test` builds run in an isolated temp folder.
    //!
    //! Only `std` is used: both UI files stay rust-script-buildable without serde.

    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    static HOME_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

    /// Pin the state/home directory for this process (used after the
    /// installer copies itself into the Program Files install directory).
    pub fn set_home_override(path: PathBuf) {
        let _ = HOME_OVERRIDE.set(path);
    }

    /// Base directory for the whole DSA Next installation (binaries, downloads,
    /// images, settings and state JSON).
    pub fn home_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("DSA_NEXT_HOME") {
            let dir = dir.trim();
            if !dir.is_empty() {
                return PathBuf::from(dir);
            }
        }
        if let Some(dir) = HOME_OVERRIDE.get() {
            return dir.clone();
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                // <install>\settings\DsaSettings.exe belongs to <install>, the single
                // install directory that holds dsa-next-state.json and dsa.exe.
                if parent
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case("settings"))
                {
                    if let Some(root) = parent.parent() {
                        return root.to_path_buf();
                    }
                }
                return parent.to_path_buf();
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            return cwd;
        }
        #[cfg(windows)]
        {
            PathBuf::from(r"C:\Program Files\DSA Next")
        }
        #[cfg(target_os = "macos")]
        {
            PathBuf::from("/Applications/DSA Next")
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            PathBuf::from("/opt/DSA Next")
        }
    }

    /// Single JSON state file shared by settings and window UI.
    pub fn state_file() -> PathBuf {
        home_dir().join("dsa-next-state.json")
    }

    /// Reads all key/value pairs from the JSON file, with a legacy registry fallback
    /// on Windows when the JSON file does not exist yet.
    pub fn all() -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        if let Ok(text) = std::fs::read_to_string(state_file()) {
            parse_object(&text, &mut map);
        } else {
            #[cfg(windows)]
            registry::load_all(&mut map);
        }
        map
    }

    /// Reads one value: JSON file first, then legacy Windows registry values.
    pub fn get(name: &str) -> Option<String> {
        if let Ok(text) = std::fs::read_to_string(state_file()) {
            let mut map = BTreeMap::new();
            parse_object(&text, &mut map);
            if let Some(v) = map.get(name) {
                return Some(v.clone());
            }
        }
        #[cfg(windows)]
        {
            if let Some(v) = registry::read(name) {
                return Some(v);
            }
        }
        None
    }

    /// Writes one key atomically and mirrors it to the Windows registry.
    pub fn set(name: &str, value: &str) -> bool {
        let mut map = all();
        map.insert(name.to_string(), value.to_string());
        if !write_all(&map) {
            return false;
        }
        #[cfg(windows)]
        {
            registry::write(name, value);
        }
        true
    }

    /// Writes several keys in one atomic file update (used by settings save).
    pub fn set_many(pairs: &[(&str, &str)]) -> bool {
        let mut map = all();
        for (name, value) in pairs {
            map.insert((*name).to_string(), (*value).to_string());
        }
        if !write_all(&map) {
            return false;
        }
        #[cfg(windows)]
        {
            for (name, value) in pairs {
                registry::write(name, value);
            }
        }
        true
    }

    /// Deletes a key from the JSON store and the Windows registry mirror.
    pub fn remove(name: &str) {
        let mut map = all();
        if map.remove(name).is_some() {
            let _ = write_all(&map);
        }
        #[cfg(windows)]
        {
            registry::delete(name);
        }
    }

    fn write_all(map: &BTreeMap<String, String>) -> bool {
        let path = state_file();
        if let Some(parent) = path.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                return false;
            }
        }
        let mut text = String::from("{\n");
        for (i, (key, value)) in map.iter().enumerate() {
            text.push_str("  ");
            push_json_string(&mut text, key);
            text.push_str(": ");
            push_json_string(&mut text, value);
            if i + 1 < map.len() {
                text.push(',');
            }
            text.push('\n');
        }
        text.push_str("}\n");

        let tmp = path.with_extension(format!("json.tmp.{}", std::process::id()));
        if std::fs::write(&tmp, text.as_bytes()).is_err() {
            return false;
        }
        // On Windows rename fails if the destination exists; remove then retry.
        if path.exists() {
            let _ = std::fs::remove_file(&path);
        }
        for _ in 0..5 {
            if std::fs::rename(&tmp, &path).is_ok() {
                return true;
            }
            let _ = std::fs::remove_file(&path);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = std::fs::remove_file(&tmp);
        false
    }

    fn push_json_string(out: &mut String, s: &str) {
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }

    /// Minimal flat-object JSON parser (string keys, string values); ignores any
    /// non-string entries so hand-edited files never panic the UI.
    fn parse_object(text: &str, out: &mut BTreeMap<String, String>) {
        let b = text.as_bytes();
        let mut i = 0usize;
        let skip_ws = |i: &mut usize| {
            while *i < b.len() && b[*i].is_ascii_whitespace() {
                *i += 1;
            }
        };
        skip_ws(&mut i);
        if i >= b.len() || b[i] != b'{' {
            return;
        }
        i += 1;
        loop {
            skip_ws(&mut i);
            if i >= b.len() {
                break;
            }
            if b[i] == b'}' {
                break;
            }
            if b[i] == b',' {
                i += 1;
                continue;
            }
            let Some(key) = parse_string(b, &mut i) else {
                break;
            };
            skip_ws(&mut i);
            if i >= b.len() || b[i] != b':' {
                break;
            }
            i += 1;
            skip_ws(&mut i);
            if i < b.len() && b[i] == b'"' {
                if let Some(value) = parse_string(b, &mut i) {
                    out.insert(key, value);
                }
            } else {
                // Skip a non-string JSON value (number, bool, null, object, array).
                let mut depth = 0i32;
                while i < b.len() {
                    match b[i] {
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            if depth == 0 {
                                break;
                            }
                            depth -= 1;
                        }
                        b',' if depth == 0 => break,
                        _ => {}
                    }
                    i += 1;
                }
            }
        }
    }

    fn parse_string(b: &[u8], i: &mut usize) -> Option<String> {
        if *i >= b.len() || b[*i] != b'"' {
            return None;
        }
        *i += 1;
        let mut out = String::new();
        while *i < b.len() {
            let c = b[*i];
            *i += 1;
            match c {
                b'"' => return Some(out),
                b'\\' => {
                    if *i >= b.len() {
                        return None;
                    }
                    let esc = b[*i];
                    *i += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if *i + 4 <= b.len() {
                                let hex = std::str::from_utf8(&b[*i..*i + 4]).ok()?;
                                if let Ok(code) = u32::from_str_radix(hex, 16) {
                                    if let Some(ch) = char::from_u32(code) {
                                        out.push(ch);
                                    }
                                }
                                *i += 4;
                            }
                        }
                        other => out.push(other as char),
                    }
                }
                _ => {
                    // Advance a full UTF-8 code point when possible.
                    let start = *i - 1;
                    let len = utf8_len(c).min(b.len() - start);
                    out.push_str(std::str::from_utf8(&b[start..start + len]).unwrap_or(""));
                    *i = start + len;
                }
            }
        }
        None
    }

    fn utf8_len(first: u8) -> usize {
        if first < 0x80 {
            1
        } else if first & 0xE0 == 0xC0 {
            2
        } else if first & 0xF0 == 0xE0 {
            3
        } else if first & 0xF8 == 0xF0 {
            4
        } else {
            1
        }
    }

    /// Legacy Windows registry mirror (`HKCU\Software\DSA Next`). Keeps older DSA
    /// components interoperable while JSON is the cross-platform source of truth.
    #[cfg(windows)]
    mod registry {
        use std::ffi::c_void;
        use std::collections::BTreeMap;

        const KEY: &str = "Software\\DSA Next";
        const REG_SZ: u32 = 1;
        const KEY_READ: u32 = 0x20019;
        const KEY_ALL_ACCESS: u32 = 0xF003F;

        #[cfg(target_os = "windows")]
#[link(name = "advapi32")]
        extern "system" {
            fn RegCreateKeyExW(
                hkey: *mut c_void,
                subkey: *const u16,
                reserved: u32,
                class: *mut u16,
                options: u32,
                sam: u32,
                security: *const c_void,
                result: *mut *mut c_void,
                disposition: *mut u32,
            ) -> i32;
            fn RegOpenKeyExW(
                hkey: *mut c_void,
                subkey: *const u16,
                options: u32,
                sam: u32,
                result: *mut *mut c_void,
            ) -> i32;
            fn RegSetValueExW(
                hkey: *mut c_void,
                name: *const u16,
                reserved: u32,
                typ: u32,
                data: *const u8,
                cb: u32,
            ) -> i32;
            fn RegDeleteValueW(hkey: *mut c_void, name: *const u16) -> i32;
            fn RegEnumValueW(
                hkey: *mut c_void,
                index: u32,
                name: *mut u16,
                name_len: *mut u32,
                reserved: *const u32,
                typ: *mut u32,
                data: *mut u8,
                data_len: *mut u32,
            ) -> i32;
            fn RegQueryValueExW(
                hkey: *mut c_void,
                name: *const u16,
                reserved: *mut u32,
                typ: *mut u32,
                data: *mut u8,
                cb: *mut u32,
            ) -> i32;
            fn RegCloseKey(hkey: *mut c_void) -> i32;
        }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
        fn hkcu() -> *mut c_void {
            (0x80000001u32 as i32) as isize as *mut c_void
        }

        fn wide(s: &str) -> Vec<u16> {
            s.encode_utf16().chain(std::iter::once(0)).collect()
        }

        fn open_read() -> Option<*mut c_void> {
            let sub = wide(KEY);
            let mut key: *mut c_void = std::ptr::null_mut();
            (unsafe { RegOpenKeyExW(hkcu(), sub.as_ptr(), 0, KEY_READ, &mut key) } == 0).then_some(key)
        }

        fn open_write() -> Option<*mut c_void> {
            let sub = wide(KEY);
            let mut key: *mut c_void = std::ptr::null_mut();
            let mut disp = 0u32;
            let r = unsafe {
                RegCreateKeyExW(
                    hkcu(),
                    sub.as_ptr(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    KEY_ALL_ACCESS,
                    std::ptr::null(),
                    &mut key,
                    &mut disp,
                )
            };
            (r == 0).then_some(key)
        }

        fn read_at(key: *mut c_void, name: &str) -> Option<String> {
            let name = wide(name);
            unsafe {
                let mut ty = 0u32;
                let mut cb = 0u32;
                if RegQueryValueExW(
                    key,
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    &mut ty,
                    std::ptr::null_mut(),
                    &mut cb,
                ) != 0
                    || ty != REG_SZ
                    || cb == 0
                {
                    return None;
                }
                let mut buf = vec![0u16; (cb as usize + 1) / 2 + 1];
                let mut cb2 = (buf.len() * 2) as u32;
                if RegQueryValueExW(
                    key,
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    &mut ty,
                    buf.as_mut_ptr() as *mut u8,
                    &mut cb2,
                ) != 0
                {
                    return None;
                }
                let n = (cb2 as usize / 2).min(buf.len());
                let end = buf[..n].iter().position(|&c| c == 0).unwrap_or(n);
                String::from_utf16(&buf[..end]).ok()
            }
        }

        pub fn read(name: &str) -> Option<String> {
            let key = open_read()?;
            let value = read_at(key, name);
            unsafe { RegCloseKey(key) };
            value
        }

        pub fn load_all(map: &mut BTreeMap<String, String>) {
            let Some(key) = open_read() else { return };
            unsafe {
                let mut index = 0u32;
                loop {
                    let mut name = [0u16; 256];
                    let mut name_len = name.len() as u32;
                    let mut ty = 0u32;
                    if RegEnumValueW(
                        key,
                        index,
                        name.as_mut_ptr(),
                        &mut name_len,
                        std::ptr::null(),
                        &mut ty,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    ) != 0
                    {
                        break;
                    }
                    index += 1;
                    if ty != REG_SZ {
                        continue;
                    }
                    let n = (name_len as usize).min(name.len());
                    let end = name[..n].iter().position(|&c| c == 0).unwrap_or(n);
                    let name = String::from_utf16_lossy(&name[..end]);
                    if let Some(value) = read_at(key, &name) {
                        map.insert(name, value);
                    }
                }
                RegCloseKey(key);
            }
        }

        pub fn write(name: &str, value: &str) {
            let Some(key) = open_write() else { return };
            let name = wide(name);
            let data = wide(value);
            unsafe {
                let _ = RegSetValueExW(
                    key,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    data.as_ptr() as *const u8,
                    (data.len() * 2) as u32,
                );
                RegCloseKey(key);
            }
        }

        pub fn delete(name: &str) {
            let Some(key) = open_write() else { return };
            let name = wide(name);
            unsafe {
                let _ = RegDeleteValueW(key, name.as_ptr());
                RegCloseKey(key);
            }
        }
    }

}

use std::f32::consts::{PI, TAU};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, TextureHandle, TextureId, TextureOptions, Ui, Vec2,
};

const APP_NAME: &str = "DSA Next";

// macOS Tahoe window geometry (the visible card is the full 720×480 client
// area; no transparent shadow padding is reserved around the native window).
const WIN_W: f32 = 720.0;
const WIN_H: f32 = 480.0;
const WIN_RADIUS: f32 = 18.0;
const BAR_H: f32 = 38.0;

// Live wallpaper decode target box (content area is 720×442 logical).
const WP_TARGET_W: u32 = 720;
const WP_TARGET_H: u32 = 442;

// Auto Cleanup interval choices (minutes) for deleting `<file>.bak` backups.
const CLEANUP_INTERVAL_MINUTES: [f32; 4] = [5.0, 10.0, 15.0, 60.0];

fn cleanup_interval_index(v: f32) -> usize {
    let mut best = 0usize;
    let mut best_d = f32::MAX;
    for (i, &opt) in CLEANUP_INTERVAL_MINUTES.iter().enumerate() {
        let d = (v - opt).abs();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

fn cleanup_interval_label(v: f32) -> &'static str {
    match cleanup_interval_index(v) {
        0 => "5 min",
        1 => "10 min",
        2 => "15 min",
        _ => "1 hour",
    }
}

// Global Liquid-Glass strength (0.0..2.0, 1.0 = designed default). Every
// `paint_glass` call reads this, so one slider drives all glass UI.
static GLASS_LEVEL_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000);

// Whether the glassic effect is enabled on the Control Center settings menu;
// inside it every tile becomes a neutral double-layer card instead of the
// flat black classic card.
static GLASS_MENU_ON: AtomicBool = AtomicBool::new(false);

fn glass_menu_on() -> bool {
    GLASS_MENU_ON.load(Ordering::Relaxed)
}

fn glass_set_level(v: f32) {
    GLASS_LEVEL_BITS.store(v.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
}

fn glass_level() -> f32 {
    f32::from_bits(GLASS_LEVEL_BITS.load(Ordering::Relaxed)).clamp(0.0, 2.0)
}

// ---------------------------------------------------------------------------
// Live wallpaper — decoded in-process through raw Media Foundation COM FFI.
// Only Windows system DLLs (mfplat / mfreadwrite / ole32) are linked, so no
// external executable is ever launched at runtime.
// ---------------------------------------------------------------------------
mod mfw {
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    #[repr(C)]
    #[derive(Clone, Copy)]
    #[allow(dead_code)] // laid out for FFI; written by const fn, read by DLLs
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }

    const fn guid(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> Guid {
        Guid { d1, d2, d3, d4 }
    }

    // GUIDs verified against the windows 0.58.0 MediaFoundation bindings.
    const MF_MT_MAJOR_TYPE: Guid =
        guid(0x48eba18e, 0xf8c9, 0x4687, [0xbf, 0x11, 0x0a, 0x74, 0xc9, 0xf9, 0x6a, 0x8f]);
    const MF_MT_SUBTYPE: Guid =
        guid(0xf7e34c9a, 0x42e8, 0x4714, [0xb7, 0x4b, 0xcb, 0x29, 0xd7, 0x2c, 0x35, 0xe5]);
    const MF_MT_FRAME_SIZE: Guid =
        guid(0x1652c33d, 0xd6b2, 0x4012, [0xb8, 0x34, 0x72, 0x03, 0x08, 0x49, 0xa3, 0x7d]);
    const MF_MT_DEFAULT_STRIDE: Guid =
        guid(0x644b4e48, 0x1e02, 0x4516, [0xb0, 0xeb, 0xc0, 0x1c, 0xa9, 0xd4, 0x9a, 0xc6]);
    const MF_TYPE_VIDEO: Guid =
        guid(0x73646976, 0x0000, 0x0010, [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71]);
    const MF_FMT_RGB32: Guid =
        guid(0x00000016, 0x0000, 0x0010, [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71]);
    const READER_ENABLE_VIDEO_PROC: Guid =
        guid(0xfb394f3d, 0xccf1, 0x42ee, [0xbb, 0xb3, 0xf9, 0xb8, 0x45, 0xd5, 0x68, 0x1d]);
    const GUID_NULL: Guid = guid(0, 0, 0, [0; 8]);

    const MF_VERSION: u32 = 0x0002_0070; // 0x00020070 == MF_VERSION
    const FIRST_VIDEO: u32 = (-4i32) as u32;
    const VT_I8: u16 = 3;

    /// BGRA→RGBA frame handed from the decoder thread to the UI thread.
    pub struct FrameSlot {
        pub seq: u64,
        pub w: u32,
        pub h: u32,
        pub rgba: Vec<u8>,
        /// Generation of the clip that owns this slot. Bumped on every
        /// switch so a detached old decoder can never publish a stale frame.
        pub gen: u64,
    }

    impl FrameSlot {
        pub fn new() -> Self {
            Self {
                seq: 0,
                w: 0,
                h: 0,
                rgba: Vec::new(),
                gen: 0,
            }
        }
    }

    #[repr(C)]
    #[allow(dead_code)] // PROPVARIANT bytes consumed by IMFSourceReader::SetCurrentPosition
    struct PropVar {
        vt: u16,
        _r1: u16,
        _r2: u16,
        _r3: u16,
        val: i64,
    }

    #[cfg(target_os = "windows")]
#[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
        fn CoUninitialize();
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "mfplat")]
    extern "system" {
        fn MFStartup(version: u32, flags: u32) -> i32;
        fn MFShutdown() -> i32;
        fn MFCreateMediaType(out: *mut *mut c_void) -> i32;
        fn MFCreateAttributes(out: *mut *mut c_void, initial: u32) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "mfreadwrite")]
    extern "system" {
        fn MFCreateSourceReaderFromURL(
            url: *const u16,
            attrs: *mut c_void,
            out: *mut *mut c_void,
        ) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    /// Fetch the n-th slot of an object's COM vtable as a typed fn pointer.
    unsafe fn vfn<F: Copy>(obj: *mut c_void, idx: usize) -> F {
        let vtbl = *(obj as *const *const *const c_void);
        std::mem::transmute_copy(&*vtbl.add(idx))
    }

    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() {
            let f: unsafe extern "system" fn(*mut c_void) -> u32 = vfn(obj, 2);
            f(obj);
        }
    }

    // IMFAttributes slots (after IUnknown 0..2, verified against bindings).
    unsafe fn set_guid(obj: *mut c_void, key: *const Guid, val: *const Guid) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, *const Guid) -> i32 =
            vfn(obj, 24);
        f(obj, key, val)
    }

    unsafe fn set_u32(obj: *mut c_void, key: *const Guid, val: u32) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, u32) -> i32 = vfn(obj, 21);
        f(obj, key, val)
    }

    unsafe fn set_u64(obj: *mut c_void, key: *const Guid, val: u64) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, u64) -> i32 = vfn(obj, 22);
        f(obj, key, val)
    }

    unsafe fn get_u32(obj: *mut c_void, key: *const Guid, out: *mut u32) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32) -> i32 = vfn(obj, 7);
        f(obj, key, out)
    }

    unsafe fn get_u64(obj: *mut c_void, key: *const Guid, out: *mut u64) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u64) -> i32 = vfn(obj, 8);
        f(obj, key, out)
    }

    // IMFSourceReader slots 5..9.
    unsafe fn get_native_type(reader: *mut c_void, index: u32, out: *mut *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
            vfn(reader, 5);
        f(reader, FIRST_VIDEO, index, out)
    }

    unsafe fn get_current_type(reader: *mut c_void, out: *mut *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut *mut c_void) -> i32 =
            vfn(reader, 6);
        f(reader, FIRST_VIDEO, ptr::null_mut(), out)
    }

    unsafe fn set_media_type(reader: *mut c_void, mt: *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut c_void) -> i32 =
            vfn(reader, 7);
        f(reader, FIRST_VIDEO, ptr::null_mut(), mt)
    }

    unsafe fn seek_start(reader: *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *const Guid, *const PropVar) -> i32 =
            vfn(reader, 8);
        let pos = PropVar {
            vt: VT_I8,
            _r1: 0,
            _r2: 0,
            _r3: 0,
            val: 0,
        };
        f(reader, &GUID_NULL, &pos)
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn read_sample(
        reader: *mut c_void,
        stream_flags: *mut u32,
        timestamp: *mut i64,
        sample: *mut *mut c_void,
    ) -> i32 {
        let f: unsafe extern "system" fn(
            *mut c_void,
            u32,
            u32,
            *mut u32,
            *mut u32,
            *mut i64,
            *mut *mut c_void,
        ) -> i32 = vfn(reader, 9);
        let mut actual: u32 = 0;
        f(reader, FIRST_VIDEO, 0, &mut actual, stream_flags, timestamp, sample)
    }

    // IMFSample slots 41 (ConvertToContiguousBuffer) / IMFMediaBuffer 3,4.
    unsafe fn contiguous_buffer(sample: *mut c_void, out: *mut *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = vfn(sample, 41);
        f(sample, out)
    }

    unsafe fn lock_buffer(
        buf: *mut c_void,
        data: *mut *mut u8,
        max_len: *mut u32,
        cur_len: *mut u32,
    ) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void, *mut *mut u8, *mut u32, *mut u32) -> i32 =
            vfn(buf, 3);
        f(buf, data, max_len, cur_len)
    }

    unsafe fn unlock_buffer(buf: *mut c_void) -> i32 {
        let f: unsafe extern "system" fn(*mut c_void) -> i32 = vfn(buf, 4);
        f(buf)
    }

    /// file:/// URL with percent-encoding for anything outside unreserved ASCII.
    fn file_url(path: &Path) -> Vec<u16> {
        let mut out = String::from("file:///");
        for ch in path.to_string_lossy().chars() {
            match ch {
                '\\' => out.push('/'),
                'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '.' | '_' | '~' | '/' | ':' => {
                    out.push(ch)
                }
                _ => {
                    let mut buf = [0u8; 4];
                    for &b in ch.encode_utf8(&mut buf).as_bytes() {
                        out.push('%');
                        out.push(char::from(b"0123456789ABCDEF"[(b >> 4) as usize]));
                        out.push(char::from(b"0123456789ABCDEF"[(b & 0x0F) as usize]));
                    }
                }
            }
        }
        out.encode_utf16().collect()
    }

    /// Build an RGB32 output media type of exactly `w`×`h`.
    unsafe fn set_out_type(reader: *mut c_void, w: u32, h: u32) -> i32 {
        let mut mt: *mut c_void = ptr::null_mut();
        if MFCreateMediaType(&mut mt) < 0 || mt.is_null() {
            return -1;
        }
        let mut hr = set_guid(mt, &MF_MT_MAJOR_TYPE, &MF_TYPE_VIDEO);
        if hr >= 0 {
            hr = set_guid(mt, &MF_MT_SUBTYPE, &MF_FMT_RGB32);
        }
        if hr >= 0 {
            // MF_MT_FRAME_SIZE packs width into the upper 32 bits.
            hr = set_u64(mt, &MF_MT_FRAME_SIZE, ((w as u64) << 32) | h as u64);
        }
        if hr >= 0 {
            hr = set_media_type(reader, mt);
        }
        release(mt);
        hr
    }

    unsafe fn current_frame_size(reader: *mut c_void) -> Option<(u32, u32)> {
        let mut mt: *mut c_void = ptr::null_mut();
        if get_current_type(reader, &mut mt) < 0 || mt.is_null() {
            return None;
        }
        let mut packed: u64 = 0;
        let hr = get_u64(mt, &MF_MT_FRAME_SIZE, &mut packed);
        release(mt);
        if hr < 0 {
            return None;
        }
        let w = (packed >> 32) as u32;
        let h = (packed & 0xFFFF_FFFF) as u32;
        if w == 0 || h == 0 {
            None
        } else {
            Some((w, h))
        }
    }

    unsafe fn output_stride(reader: *mut c_void, w: u32) -> i32 {
        let mut mt: *mut c_void = ptr::null_mut();
        if get_current_type(reader, &mut mt) < 0 || mt.is_null() {
            return (w * 4) as i32;
        }
        let mut v: u32 = 0;
        let stride = if get_u32(mt, &MF_MT_DEFAULT_STRIDE, &mut v) >= 0 {
            v as i32
        } else {
            (w * 4) as i32
        };
        release(mt);
        if stride == 0 {
            (w * 4) as i32
        } else {
            stride
        }
    }

    /// Convert one sample's BGRA frame into RGBA and publish it.
    /// `inten` is the live Intensity slider (f32 bits): it shapes contrast
    /// and saturation of every decoded frame (neutral at 1.0).
    #[allow(clippy::too_many_arguments)]
    unsafe fn publish(
        sample: *mut c_void,
        w: u32,
        h: u32,
        stride: i32,
        slot: &Mutex<FrameSlot>,
        scratch: &mut Vec<u8>,
        gen: u64,
        inten: &AtomicU32,
    ) {
        let mut buf: *mut c_void = ptr::null_mut();
        if contiguous_buffer(sample, &mut buf) < 0 || buf.is_null() {
            return;
        }
        let mut data: *mut u8 = ptr::null_mut();
        let mut max_len: u32 = 0;
        let mut cur_len: u32 = 0;
        if lock_buffer(buf, &mut data, &mut max_len, &mut cur_len) < 0 || data.is_null() {
            release(buf);
            return;
        }

        let row = if stride == 0 {
            (w * 4) as i32
        } else {
            stride
        };
        let row_bytes = row.unsigned_abs() as usize;
        let frame_bytes = w as usize * h as usize * 4;
        if row_bytes >= w as usize * 4 && cur_len as usize >= row_bytes * h as usize {
            let src = std::slice::from_raw_parts(data, row_bytes * h as usize);
            scratch.resize(frame_bytes, 0);
            // Intensity look: contrast around mid-grey + saturation push.
            let ii = f32::from_bits(inten.load(Ordering::Relaxed)).clamp(0.0, 1.5);
            let contrast = 0.55 + 0.45 * ii;
            let sat = 0.40 + 0.60 * ii;
            let shaped = (contrast - 1.0).abs() > 0.002 || (sat - 1.0).abs() > 0.002;
            for y in 0..h as usize {
                // Negative stride means the frame is stored bottom-up.
                let sy = if row < 0 { h as usize - 1 - y } else { y };
                let s = &src[sy * row_bytes..sy * row_bytes + w as usize * 4];
                let d = &mut scratch[y * w as usize * 4..(y + 1) * w as usize * 4];
                for (i, px) in s.chunks_exact(4).enumerate() {
                    let o = i * 4;
                    // RGB32 arrives as B, G, R, X — swap to R, G, B, A.
                    let (mut r, mut g2, mut b) = (px[2], px[1], px[0]);
                    if shaped {
                        let (rf, gf, bf) = (r as f32, g2 as f32, b as f32);
                        let lum = 0.299 * rf + 0.587 * gf + 0.114 * bf;
                        let sr = (lum + (rf - lum) * sat - 128.0) * contrast + 128.0;
                        let sg = (lum + (gf - lum) * sat - 128.0) * contrast + 128.0;
                        let sb = (lum + (bf - lum) * sat - 128.0) * contrast + 128.0;
                        r = sr.clamp(0.0, 255.0) as u8;
                        g2 = sg.clamp(0.0, 255.0) as u8;
                        b = sb.clamp(0.0, 255.0) as u8;
                    }
                    d[o] = r;
                    d[o + 1] = g2;
                    d[o + 2] = b;
                    d[o + 3] = 255;
                }
            }
            let mut g = slot.lock().expect("wallpaper frame slot");
            if g.gen == gen {
                g.w = w;
                g.h = h;
                g.rgba.clone_from(scratch);
                g.seq = g.seq.wrapping_add(1);
            }
        }

        unlock_buffer(buf);
        release(buf);
    }

    unsafe fn decode(
        path: &Path,
        box_w: u32,
        box_h: u32,
        slot: &Mutex<FrameSlot>,
        stop: &AtomicBool,
        speed: &AtomicU32,
        inten: &AtomicU32,
        gen: u64,
    ) {
        let url = file_url(path);
        let mut attrs: *mut c_void = ptr::null_mut();
        if MFCreateAttributes(&mut attrs, 1) >= 0 && !attrs.is_null() {
            // Lets the reader insert scaling / colour conversion as needed.
            set_u32(attrs, &READER_ENABLE_VIDEO_PROC, 1);
        }
        let mut reader: *mut c_void = ptr::null_mut();
        let hr = MFCreateSourceReaderFromURL(url.as_ptr(), attrs, &mut reader);
        if !attrs.is_null() {
            release(attrs);
        }
        if hr < 0 || reader.is_null() {
            return;
        }

        // Native size keeps the source aspect ratio; MF scales to the exact
        // frame size requested, so the output box is fitted, not stretched.
        let mut native: *mut c_void = ptr::null_mut();
        get_native_type(reader, 0, &mut native);
        let mut packed: u64 = 0;
        let native_ok = !native.is_null() && get_u64(native, &MF_MT_FRAME_SIZE, &mut packed) >= 0;
        release(native);
        if !native_ok || packed == 0 {
            release(reader);
            return;
        }
        let nat_w = (packed >> 32) as u32;
        let nat_h = (packed & 0xFFFF_FFFF) as u32;
        if nat_w == 0 || nat_h == 0 {
            release(reader);
            return;
        }

        let bw = (box_w.max(2) & !1).clamp(320, 1600);
        let bh = (box_h.max(2) & !1).clamp(200, 1200);
        let nat_aspect = nat_w as f32 / nat_h as f32;
        let box_aspect = bw as f32 / bh as f32;
        let (mut ow, mut oh) = if nat_aspect >= box_aspect {
            (bw, (((bw as f32 / nat_aspect) as u32).max(2) & !1))
        } else {
            (((bh as f32 * nat_aspect) as u32).max(2) & !1, bh)
        };

        let mut hr = set_out_type(reader, ow, oh);
        if hr < 0 {
            // Some decoders refuse scaled output — fall back to native size.
            ow = nat_w;
            oh = nat_h;
            hr = set_out_type(reader, ow, oh);
        }
        if hr < 0 {
            release(reader);
            return;
        }

        let mut stride = output_stride(reader, ow);
        let mut scratch: Vec<u8> = Vec::new();
        let mut base = Instant::now();
        let mut fails = 0u32;

        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let mut flags: u32 = 0;
            let mut ts: i64 = 0;
            let mut sample: *mut c_void = ptr::null_mut();
            let hr = read_sample(reader, &mut flags, &mut ts, &mut sample);
            if hr < 0 {
                // Some readers surface end-of-stream as an error code.
                // Loop instead of dying — a dead thread froze the wallpaper.
                release(sample);
                fails += 1;
                if fails > 5 || seek_start(reader) < 0 {
                    break;
                }
                base = Instant::now();
                thread::sleep(Duration::from_millis(40));
                continue;
            }
            fails = 0;
            if flags & 0x1 != 0 {
                // MF_SOURCE_READERF_ERROR
                release(sample);
                break;
            }
            if flags & 0x10 != 0 {
                // MF_SOURCE_READERF_CURRENTMEDIATYPE_CHANGED
                if let Some((w2, h2)) = current_frame_size(reader) {
                    ow = w2;
                    oh = h2;
                }
                stride = output_stride(reader, ow);
            }
            if flags & 0x2 != 0 {
                // MF_SOURCE_READERF_ENDOFSTREAM — loop back to the start.
                release(sample);
                seek_start(reader);
                base = Instant::now();
                continue;
            }
            if !sample.is_null() {
                publish(sample, ow, oh, stride, slot, &mut scratch, gen, inten);
                release(sample);
            }

            // Pace against the sample timestamp (100 ns units), scaled by the
            // live Speed slider: higher speed shortens every gap.
            let rate = f32::from_bits(speed.load(Ordering::Relaxed)).clamp(0.1, 4.0);
            let elapsed =
                Duration::from_nanos((ts.max(0) as f64 * 100.0 / rate as f64) as u64);
            let behind = now_since(base, elapsed);
            if let Some(gap) = behind {
                if gap <= Duration::from_millis(100) {
                    thread::sleep(gap);
                } else {
                    // Big gap after a seek/stall: re-anchor instead of waiting.
                    base = Instant::now() - elapsed;
                }
            }
        }

        release(reader);
    }

    /// Time left until `base + elapsed`, or None if we are already behind.
    fn now_since(base: Instant, elapsed: Duration) -> Option<Duration> {
        let target = base + elapsed;
        let now = Instant::now();
        if target > now {
            Some(target - now)
        } else {
            None
        }
    }

    fn run(
        path: PathBuf,
        box_w: u32,
        box_h: u32,
        slot: Arc<Mutex<FrameSlot>>,
        stop: Arc<AtomicBool>,
        speed: Arc<AtomicU32>,
        inten: Arc<AtomicU32>,
        gen: u64,
    ) {
        // COM is required on this thread; MFStartup pairs with MFShutdown.
        let com = unsafe { CoInitializeEx(ptr::null_mut(), 0) } >= 0; // COINIT_MULTITHREADED
        if unsafe { MFStartup(MF_VERSION, 0) } >= 0 {
            unsafe { decode(&path, box_w, box_h, &slot, &stop, &speed, &inten, gen) };
            unsafe { MFShutdown() };
        }
        if com {
            unsafe { CoUninitialize() };
        }
    }

    /// Start the decoder thread for `path`. Returns None only if spawn fails.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        path: PathBuf,
        box_w: u32,
        box_h: u32,
        slot: Arc<Mutex<FrameSlot>>,
        stop: Arc<AtomicBool>,
        speed: Arc<AtomicU32>,
        inten: Arc<AtomicU32>,
        gen: u64,
    ) -> Option<thread::JoinHandle<()>> {
        thread::Builder::new()
            .name("wsa-wallpaper-dec".into())
            .spawn(move || run(path, box_w, box_h, slot, stop, speed, inten, gen))
            .ok()
    }
}

// ---------------------------------------------------------------------------
// Tokens (Hive)
// ---------------------------------------------------------------------------

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn rgba(hex: u32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (hex >> 16) as u8,
        (hex >> 8) as u8,
        hex as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn tint(base: Color32, over: Color32) -> Color32 {
    let a = over.a() as f32 / 255.0;
    let mix = |x: u8, y: u8| (x as f32 * (1.0 - a) + y as f32 * a).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(base.r(), over.r()),
        mix(base.g(), over.g()),
        mix(base.b(), over.b()),
        base.a(),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // static Comb theme active; Wax kept in token table
enum HiveVariant {
    Wax,
    Comb,
}

#[derive(Clone)]
#[allow(dead_code)] // design-token set; not every token is used by every screen
struct Palette {
    primary: Color32,
    on_primary: Color32,
    surface: Color32,
    surface_low: Color32,
    on_surface: Color32,
    on_surface_variant: Color32,
    outline: Color32,
    outline_variant: Color32,
    card: Color32,
    card_border: Color32,
    comb_line: Color32,
    comb_glow: Color32,
}

impl Palette {
    fn hive(variant: HiveVariant) -> Self {
        let (dark, primary, on_primary, pc, surface, low, cont, high, on_surf, on_var, outline,
             outline_v) = match variant {
            HiveVariant::Wax => (
                false, 0x8A5100, 0xFFFFFF, 0xFFDDB3, 0xFFF8F3, 0xFCF2E9, 0xF8ECE1, 0xF3E5D7,
                0x1F1B16, 0x5C4F43, 0x85766A, 0xDDCBBA,
            ),
            HiveVariant::Comb => (
                true, 0xFFB95F, 0x2C1600, 0x5A3A0E, 0x121214, 0x151517, 0x1A1A1D, 0x212124,
                0xEDE6DD, 0xABA195, 0x8D8379, 0x34312D,
            ),
        };
        let card_tint = tint(rgb(cont), rgba(pc, if dark { 0.12 } else { 0.18 }));
        let card = Color32::from_rgba_unmultiplied(
            card_tint.r(),
            card_tint.g(),
            card_tint.b(),
            ((if dark { 0.90_f32 } else { 0.92_f32 }) * 255.0).round() as u8,
        );
        let _ = high;
        Self {
            primary: rgb(primary),
            on_primary: rgb(on_primary),
            surface: rgb(surface),
            surface_low: rgb(low),
            on_surface: rgb(on_surf),
            on_surface_variant: rgb(on_var),
            outline: rgb(outline),
            outline_variant: rgb(outline_v),
            card,
            card_border: rgba(primary, if dark { 0.14 } else { 0.16 }),
            comb_line: rgba(primary, if dark { 0.27 } else { 0.11 }),
            comb_glow: if dark {
                rgba(0xFF9E2E, 0.70)
            } else {
                rgba(0xFFB85E, 0.75)
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------

/// Resolves the one shared `assets\` folder shipped beside the executables.
fn find_assets_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("DSA_NEXT_ASSETS") {
        let dir = PathBuf::from(dir);
        if dir.is_dir() {
            return Some(dir);
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(Path::to_path_buf);
        for _ in 0..6 {
            let Some(here) = dir else { break };
            candidates.push(here.join("assets"));
            dir = here.parent().map(Path::to_path_buf);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets"));
    }
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR") {
        candidates.push(Path::new(manifest).join("assets"));
    }
    candidates.into_iter().find(|dir| dir.is_dir())
}

fn asset_path(relative: &str) -> Option<PathBuf> {
    let relative = relative.trim_start_matches(['/', '\\']);
    find_assets_dir()
        .map(|dir| dir.join(relative))
        .filter(|path| path.is_file())
}

fn asset_bytes(relative: &str) -> Option<Vec<u8>> {
    fs::read(asset_path(relative)?).ok()
}

fn windows_fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts")
}

fn load_system_font(fonts: &mut FontDefinitions, key: &str, file: &str) -> bool {
    let path = windows_fonts_dir().join(file);
    match fs::read(&path) {
        Ok(bytes) => {
            fonts.font_data.insert(
                key.to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            true
        }
        Err(_) => false,
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Bundled open-source Inter static TTFs (SIL OFL) are read at runtime
    // from the shared assets\fonts folder; otherwise fall back to Segoe UI.
    let faces: [(&str, &str, &str); 4] = [
        ("Inter Regular", "fonts/Inter-Regular.ttf", "segoeui.ttf"),
        ("Inter Medium", "fonts/Inter-Medium.ttf", "seguisb.ttf"),
        ("Inter SemiBold", "fonts/Inter-SemiBold.ttf", "seguisb.ttf"),
        ("Inter Bold", "fonts/Inter-Bold.ttf", "segoeuib.ttf"),
    ];
    for (key, relative, fallback) in faces {
        let bytes = asset_bytes(relative)
            .or_else(|| fs::read(windows_fonts_dir().join(fallback)).ok());
        if let Some(bytes) = bytes {
            fonts
                .font_data
                .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
        }
    }

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    if fonts.font_data.contains_key("Inter Regular") {
        prop.insert(0, "Inter Regular".to_owned());
    }
    let fallback = prop.clone();

    // Wire each weight directly to its real static Inter face (no aliasing bug).
    for key in ["Inter Medium", "Inter SemiBold", "Inter Bold"] {
        let mut chain = fallback.clone();
        if fonts.font_data.contains_key(key) {
            chain.insert(0, key.to_owned());
        }
        fonts
            .families
            .insert(FontFamily::Name(key.into()), chain);
    }

    let mono = load_system_font(&mut fonts, "Consolas", "consola.ttf");
    let mono_chain = fonts.families.entry(FontFamily::Monospace).or_default();
    if mono {
        mono_chain.insert(0, "Consolas".to_owned());
    }
    ctx.set_fonts(fonts);
}

fn font(size: f32, weight: Weight) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name("Inter Medium".into()),
        Weight::SemiBold => FontFamily::Name("Inter SemiBold".into()),
        Weight::Bold => FontFamily::Name("Inter Bold".into()),
    };
    FontId::new(size, family)
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // complete weight set matching bundled Inter faces
enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

// ---------------------------------------------------------------------------
// Multi-style animated backdrops (all keep background geometry anchored;
// only waves, sweeps, pulses, and light respond smoothly to the cursor)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum AnimStyle {
    Hex = 0,
    SciFi = 1,
    Cinematic = 2,
    Particles = 3,
    Matrix = 4,
    MatrixRain = 5,
    WarpGrid = 6,
    Aurora = 7,
    Anime = 8,
    Ocean = 9,
    Starfield = 10,
    Bokeh = 11,
    Nebula = 12,
}

impl AnimStyle {
    const ALL: [AnimStyle; 13] = [
        AnimStyle::Hex,
        AnimStyle::SciFi,
        AnimStyle::Cinematic,
        AnimStyle::Particles,
        AnimStyle::Matrix,
        AnimStyle::MatrixRain,
        AnimStyle::WarpGrid,
        AnimStyle::Aurora,
        AnimStyle::Anime,
        AnimStyle::Ocean,
        AnimStyle::Starfield,
        AnimStyle::Bokeh,
        AnimStyle::Nebula,
    ];

    fn label(self) -> &'static str {
        match self {
            AnimStyle::Hex => "Hex",
            AnimStyle::SciFi => "Sci-Fi",
            AnimStyle::Cinematic => "Cinematic",
            AnimStyle::Particles => "Particles",
            AnimStyle::Matrix => "LED Array",
            AnimStyle::MatrixRain => "Matrix Rain",
            AnimStyle::WarpGrid => "Warp Grid",
            AnimStyle::Aurora => "Aurora",
            AnimStyle::Anime => "Anime Sky",
            AnimStyle::Ocean => "Ocean",
            AnimStyle::Starfield => "Starfield",
            AnimStyle::Bokeh => "Bokeh",
            AnimStyle::Nebula => "Nebula",
        }
    }

    /// Registry round-trip: map the saved label back to its backdrop style.
    fn from_label(label: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|m| m.label().eq_ignore_ascii_case(label))
    }

    fn accent(self) -> Color32 {
        match self {
            AnimStyle::MatrixRain => rgb(0x38E874),
            AnimStyle::WarpGrid => rgb(0x5AC8FA),
            AnimStyle::Aurora => rgb(0x5FE3B5),
            AnimStyle::Anime => rgb(0xFF9FBE),
            AnimStyle::Ocean => rgb(0x4FD8FF),
            AnimStyle::Starfield => rgb(0xB9CCFF),
            AnimStyle::Bokeh => rgb(0xFFC98A),
            AnimStyle::Nebula => rgb(0xC792FF),
            _ => rgb(0xFFB95F),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppSection {
    DsaNext,
    Apps,
    AdvancedSettings,
    About,
}

impl AppSection {
    const ALL: [AppSection; 4] = [
        AppSection::DsaNext,
        AppSection::Apps,
        AppSection::AdvancedSettings,
        AppSection::About,
    ];

    fn label(self, wsa_installed: bool, update_page: bool) -> &'static str {
        match self {
            AppSection::DsaNext => {
                if update_page {
                    "DSA Next Update"
                } else if wsa_installed {
                    "DSA Next"
                } else {
                    "DSA Next Installer"
                }
            }
            AppSection::Apps => "Apps",
            AppSection::AdvancedSettings => "Advanced Settings",
            AppSection::About => "About",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CcPage {
    Main,
    Themes,
}

struct ParticleNode {
    /// Normalized home coordinates in [0, 1] x [0, 1].
    nx: f32,
    ny: f32,
    phase: f32,
    speed: f32,
    size: f32,
}

fn build_particles() -> Vec<ParticleNode> {
    let cols = 13usize;
    let rows = 8usize;
    let mut nodes = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let fi = (r * cols + c) as f32;
            let jx = (hash2(c as f32 * 3.17, r as f32 * 5.71) - 0.5) * 0.68;
            let jy = (hash2(r as f32 * 7.13, c as f32 * 2.93) - 0.5) * 0.68;
            let nx = ((c as f32 + 0.5 + jx) / cols as f32).clamp(0.03, 0.97);
            let ny = ((r as f32 + 0.5 + jy) / rows as f32).clamp(0.04, 0.96);
            nodes.push(ParticleNode {
                nx,
                ny,
                phase: hash2(fi, 19.3) * TAU,
                speed: 0.45 + 0.55 * hash2(fi, 41.7),
                size: 1.35 + 1.35 * hash2(fi, 73.1),
            });
        }
    }
    nodes
}

struct CombBackdrop {
    tex: Option<TextureHandle>,
    /// Downsampled frost snapshot of the backdrop, painted behind glass panels.
    blur_tex: Option<TextureHandle>,
    blur_last: f64,
    start: Instant,
    last: f64,
    phase: f32,
    prev_t: f64,
    sig: (u32, u32, u32, u32, u32, u32, u8, bool),
    particles: Vec<ParticleNode>,
}

#[derive(Clone, Copy)]
struct CombStyle {
    mode: AnimStyle,
    line: [f32; 4],
    glow: [f32; 4],
    strength: f32,
    speed: f32,
    pulse_enabled: bool,
    origin: (f32, f32),
    reveal_seconds: f32,
    bottom_radius: f32,
}

impl Default for CombBackdrop {
    fn default() -> Self {
        Self {
            tex: None,
            blur_tex: None,
            blur_last: -1.0,
            start: Instant::now(),
            last: -1.0,
            phase: 0.0,
            prev_t: 0.0,
            sig: (0, 0, 0, 0, 0, 0, 255, false),
            particles: build_particles(),
        }
    }
}

fn bottom_rounded_rect_sdf(px: f32, py: f32, w: f32, h: f32, r: f32) -> f32 {
    let hw = w * 0.5;
    let hh = h * 0.5;
    // Top edge meets the solid title bar cleanly (square top corners);
    // bottom corners match the window's rounded radius.
    let eff_r = if py < hh { 0.0 } else { r };
    let qx = (px - hw).abs() - (hw - eff_r);
    let qy = (py - hh).abs() - (hh - eff_r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - eff_r
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn hex_coords(px: f32, py: f32) -> (f32, f32, f32, f32) {
    let sx = 1.0f32;
    let sy = 1.7320508f32;
    let cx = ((px / sx) + 0.5).floor();
    let cy = ((py / sy) + 0.5).floor();
    let cx2 = (((px - 0.5) / sx) + 0.5).floor();
    let cy2 = (((py - 1.0) / sy) + 0.5).floor();
    let hx = px - cx * sx;
    let hy = py - cy * sy;
    let hx2 = px - (cx2 + 0.5) * sx;
    let hy2 = py - (cy2 + 0.5) * sy;
    if hx * hx + hy * hy < hx2 * hx2 + hy2 * hy2 {
        (hx, hy, cx, cy)
    } else {
        (hx2, hy2, cx2 + 0.5, cy2 + 0.5)
    }
}

fn hex_dist(x: f32, y: f32) -> f32 {
    let ax = x.abs();
    let ay = y.abs();
    (ax * 0.5 + ay * 0.8660254).max(ax)
}

fn hash2(x: f32, y: f32) -> f32 {
    fract((x * 127.1 + y * 311.7).sin() * 43758.5453)
}

impl CombBackdrop {
    /// Render/refresh the backdrop texture and return its id.
    fn ensure_tex(&mut self, ui: &Ui, rect: Rect, style: CombStyle) -> Option<TextureId> {
        let now = self.start.elapsed().as_secs_f64();
        let dt = (now - self.prev_t).clamp(0.0, 0.1) as f32;
        self.prev_t = now;
        self.phase += dt * style.speed;

        let ppp = ui.ctx().pixels_per_point();
        let max_w = 560.0;
        let scale = ((rect.width() * ppp) / max_w).max(1.0);
        let w = ((rect.width() * ppp) / scale).round().max(1.0) as usize;
        let h = ((rect.height() * ppp) / scale).round().max(1.0) as usize;
        let sig = (
            w as u32,
            h as u32,
            style.line.iter().fold(0u32, |a, v| a.wrapping_mul(31).wrapping_add(v.to_bits())),
            style.glow.iter().fold(0u32, |a, v| a.wrapping_mul(31).wrapping_add(v.to_bits())),
            style.strength.to_bits(),
            style.bottom_radius.to_bits(),
            style.mode as u8,
            style.pulse_enabled,
        );
        let need = self.tex.is_none() || self.sig != sig || (now - self.last) >= 0.033;
        let t = self.phase;
        let real_t = now as f32;
        if need {
            let wf = w as f32;
            let hf = h as f32;
            let k = wf / rect.width().max(1.0);
            let cell = 24.0 * k;
            let corner_r = style.bottom_radius * k;
            let diag = (wf * wf + hf * hf).sqrt();
            let origin = (style.origin.0 * k, style.origin.1 * k);
            let reveal = if style.reveal_seconds > 0.0 {
                let g = (real_t / style.reveal_seconds).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - g).powi(3);
                eased * diag
            } else {
                diag
            };
            let reach = 0.62_f32;
            let pulse_reach = 0.75_f32;
            let breathe = 0.78 + 0.22 * (t * TAU / 6.0).sin();
            let tt = fract(t / 4.5);
            let ring_radius = tt * diag * pulse_reach;
            let pulse_k = if style.pulse_enabled { 1.0 } else { 0.0 };
            let l = style.line;
            let g = style.glow;
            let kk = style.strength;
            let cx = wf * 0.5;
            let cy = hf * 0.5;
            let sweep_angle = (t * 0.95) % TAU;
            let mut pixels = Vec::with_capacity(w * h);

            for y in 0..h {
                for x in 0..w {
                    let px = x as f32;
                    let py = y as f32;
                    let corner_mask = if corner_r > 0.0 {
                        let sdf = bottom_rounded_rect_sdf(px + 0.5, py + 0.5, wf, hf, corner_r);
                        1.0 - smoothstep(-0.75, 0.75, sdf)
                    } else {
                        1.0
                    };
                    if corner_mask <= 0.001 {
                        pixels.push(Color32::TRANSPARENT);
                        continue;
                    }
                    let dx = px - origin.0;
                    let dy = py - origin.1;
                    let d = (dx * dx + dy * dy).sqrt();
                    let ring = (-((d - ring_radius) / (70.0 * k)).powi(2)).exp() * (1.0 - tt) * pulse_k;

                    // Default palette colors; specialized styles override tint.
                    let (mut lc, mut gc) = (l, g);
                    if style.mode == AnimStyle::Anime {
                        // Direct Makoto Shinkai-style twilight sky gradient with
                        // crescent moon, drifting dusk clouds, distant hills,
                        // and subtle cursor starlight bloom.
                        let nx = px / wf.max(1.0);
                        let ny = py / hf.max(1.0);
                        let par_x = (origin.0 / wf.max(1.0) - 0.5) * 0.025;
                        let par_y = (origin.1 / hf.max(1.0) - 0.5) * 0.015;

                        // Smooth 4-stop twilight sky: deep indigo -> violet -> dusk rose -> warm peach
                        let mix3 = |a: [f32; 3], b: [f32; 3], s: f32| -> [f32; 3] {
                            [
                                a[0] + (b[0] - a[0]) * s,
                                a[1] + (b[1] - a[1]) * s,
                                a[2] + (b[2] - a[2]) * s,
                            ]
                        };
                        let c0 = [0.04, 0.06, 0.16];
                        let c1 = [0.13, 0.11, 0.28];
                        let c2 = [0.36, 0.20, 0.37];
                        let c3 = [0.76, 0.42, 0.46];
                        let mut col = if ny < 0.42 {
                            mix3(c0, c1, (ny / 0.42).clamp(0.0, 1.0))
                        } else if ny < 0.72 {
                            mix3(c1, c2, ((ny - 0.42) / 0.30).clamp(0.0, 1.0))
                        } else {
                            mix3(c2, c3, ((ny - 0.72) / 0.28).clamp(0.0, 1.0))
                        };

                        // Soft glowing crescent moon with subtle parallax
                        let mx = (0.78 - par_x * 0.8) * wf;
                        let my = (0.24 - par_y * 0.8) * hf;
                        let md = ((px - mx).powi(2) + (py - my).powi(2)).sqrt();
                        let m_rad = 24.0 * k;
                        let moon_halo = (-md / (95.0 * k)).exp() * 0.42 * kk;
                        col[0] += moon_halo * 0.95;
                        col[1] += moon_halo * 0.88;
                        col[2] += moon_halo * 1.00;
                        let md_cut = ((px - (mx - 8.5 * k)).powi(2) + (py - (my - 5.5 * k)).powi(2)).sqrt();
                        let moon_disc = (1.0 - smoothstep(m_rad - 1.2 * k, m_rad + 0.8 * k, md))
                            * smoothstep(m_rad * 0.84, m_rad * 0.96, md_cut);
                        col = mix3(col, [1.0, 0.97, 0.90], moon_disc * 0.92);

                        // Layered drifting stylized dusk clouds
                        let c_shift = t * 0.012;
                        let cloud1 = (((nx + c_shift + par_x * 0.4) * 5.2).sin() * 0.5 + 0.5)
                            * (((nx * 11.5 - c_shift * 1.6) * 1.0).cos() * 0.35 + 0.65);
                        let cy1 = 0.67 + ((nx + c_shift) * 3.1).sin() * 0.03;
                        let cloud_band = (-(ny - cy1) / 0.065).powi(2);
                        let cl_a = ((-cloud_band).exp() * cloud1).clamp(0.0, 1.0) * 0.38;
                        col = mix3(col, [0.96, 0.66, 0.72], cl_a);

                        // Distant layered twilight mountain silhouettes
                        let h_near = 0.87
                            + (nx * 4.5 + par_x * 2.0).sin() * 0.045
                            + (nx * 10.5 - 1.2).cos() * 0.022;
                        let h_far = 0.81
                            + (nx * 3.2 - 0.5 + par_x).sin() * 0.055
                            + (nx * 8.1 + 0.8).sin() * 0.018;
                        let far_mask = smoothstep(h_far - 0.006, h_far + 0.006, ny);
                        let near_mask = smoothstep(h_near - 0.006, h_near + 0.006, ny);
                        col = mix3(col, [0.16, 0.11, 0.24], far_mask * 0.72);
                        col = mix3(col, [0.06, 0.05, 0.12], near_mask * 0.94);

                        // Gentle warm cursor starlight bloom + optional pulse
                        let spot = (-d / (185.0 * k)).exp() * 0.16 * kk;
                        let p_glow = ring * 0.14 * kk;
                        col[0] += spot * 1.0 + p_glow * 1.0;
                        col[1] += spot * 0.72 + p_glow * 0.72;
                        col[2] += spot * 0.86 + p_glow * 0.85;

                        pixels.push(Color32::from_rgba_unmultiplied(
                            (col[0].clamp(0.0, 1.0) * 255.0) as u8,
                            (col[1].clamp(0.0, 1.0) * 255.0) as u8,
                            (col[2].clamp(0.0, 1.0) * 255.0) as u8,
                            (corner_mask * 255.0) as u8,
                        ));
                        continue;
                    }

                    let (line_a, fill_a, glow_a) = match style.mode {
                        AnimStyle::Anime => unreachable!(),
                        AnimStyle::Hex => {
                            let grown = 1.0 - smoothstep(reveal - 90.0 * k, reveal, d);
                            let (hx, hy, _, hz) = hex_coords(px / cell, py / cell);
                            let edge = 0.5 - hex_dist(hx, hy);
                            let line_width = 1.5 / cell;
                            let line = 1.0 - smoothstep(0.0, line_width, edge);
                            let falloff = (-d / (diag * reach)).exp();
                            let shade = 0.75 + 0.5 * hash2(hz, hz * 1.37);
                            (
                                line * grown * falloff * breathe * shade * 1.6
                                    + line * grown * ring * 1.8,
                                grown * ring * 0.08 * shade,
                                (-d / (150.0 * k)).exp() * breathe * 0.32 * grown,
                            )
                        }
                        AnimStyle::SciFi => {
                            let rdx = px - cx;
                            let rdy = py - cy;
                            let rd = (rdx * rdx + rdy * rdy).sqrt();
                            let ang = rdy.atan2(rdx).rem_euclid(TAU);
                            let trail = (sweep_angle - ang).rem_euclid(TAU);
                            let sweep = (-trail * 2.4).exp();
                            let beam = 1.0 - smoothstep(0.0, 0.045, trail);
                            let ring_step = 48.0 * k;
                            let ring_mod = (rd % ring_step - ring_step * 0.5).abs();
                            let hud_rings = 1.0 - smoothstep(
                                ring_step * 0.5 - 1.35 * k,
                                ring_step * 0.5,
                                ring_mod,
                            );
                            let cross_x = 1.0 - smoothstep(0.0, 1.1 * k, rdy.abs());
                            let cross_y = 1.0 - smoothstep(0.0, 1.1 * k, rdx.abs());
                            let cross = cross_x.max(cross_y) * 0.38;
                            let tick_zone = 1.0 - smoothstep(3.0 * k, 8.0 * k, (rd - 144.0 * k).abs());
                            let tick_ang = (ang * (18.0 / PI)).fract();
                            let tick = (1.0 - smoothstep(0.0, 0.09, tick_ang.min(1.0 - tick_ang))) * tick_zone;
                            let reticle_ring = 1.0 - smoothstep(0.0, 1.8 * k, (d - 34.0 * k).abs());
                            let center_fade = (-rd / (diag * 0.62)).exp();
                            let line_a = (hud_rings * (0.42 + sweep * 1.15 + ring * 1.1)
                                + cross * (0.6 + sweep * 0.6)
                                + tick * (0.7 + sweep * 0.8))
                                * center_fade
                                + reticle_ring * 1.45;
                            let fill_a = sweep * 0.14 * center_fade * (1.0 - smoothstep(185.0 * k, 210.0 * k, rd))
                                + beam * 0.12 * center_fade;
                            let glow_a = (-d / (125.0 * k)).exp() * 0.28 + ring * 0.14;
                            (line_a, fill_a, glow_a)
                        }
                        AnimStyle::Cinematic => {
                            let nx = px / wf.max(1.0);
                            let ny = py / hf.max(1.0);
                            let mut ribbon = 0.0_f32;
                            let mut sheen = 0.0_f32;
                            for i in 0..5 {
                                let fi = i as f32;
                                let freq = 1.8 + fi * 0.52;
                                let speed = 0.42 + fi * 0.14;
                                let amp = 0.055 + 0.018 * (fi * 1.7).sin();
                                let base_y = 0.24 + fi * 0.135;
                                let wy = base_y
                                    + (nx * freq * TAU * 0.55 + t * speed + fi * 1.3).sin() * amp
                                    + (nx * 4.2 - t * speed * 0.65 + fi).cos() * (amp * 0.35);
                                let dist_y = (ny - wy).abs();
                                let crest = (-(dist_y / 0.0085).powi(2)).exp();
                                let aura = (-(dist_y / 0.085).powi(2)).exp() * 0.16;
                                ribbon += crest * (0.65 + 0.35 * (fi * 0.7).cos());
                                sheen += aura;
                            }
                            let spot = (-d / (210.0 * k)).exp();
                            let anamorphic = (-(dy / (44.0 * k)).powi(2)).exp()
                                * (-(dx / (320.0 * k)).powi(2)).exp()
                                * 0.24;
                            let line_a = ribbon * (0.72 + spot * 1.45 + ring * 0.75);
                            let fill_a = sheen * (0.55 + spot * 0.9) + anamorphic;
                            let glow_a = spot * 0.30 * breathe + ring * 0.09;
                            (line_a, fill_a, glow_a)
                        }
                        AnimStyle::Particles => {
                            let spot = (-d / (180.0 * k)).exp();
                            let vign = 1.0 - smoothstep(
                                diag * 0.25,
                                diag * 0.78,
                                ((px - cx).powi(2) + (py - cy).powi(2)).sqrt(),
                            );
                            (
                                0.0,
                                ring * 0.065 + vign * 0.025,
                                spot * 0.24 * breathe + ring * 0.10,
                            )
                        }
                        AnimStyle::Matrix => {
                            let pitch = 16.0 * k;
                            let gx = (px / pitch).floor() * pitch + pitch * 0.5;
                            let gy = (py / pitch).floor() * pitch + pitch * 0.5;
                            let cdx = gx - origin.0;
                            let cdy = gy - origin.1;
                            let cd = (cdx * cdx + cdy * cdy).sqrt();
                            let cell_ring = (-((cd - ring_radius) / (58.0 * k)).powi(2)).exp() * (1.0 - tt) * pulse_k;
                            let cell_spot = (-cd / (145.0 * k)).exp();
                            let energy = (cell_spot * 0.85 + cell_ring * 1.15).clamp(0.0, 1.35);
                            let half = (2.1 + energy * 3.0) * k;
                            let lx = (px - gx).abs();
                            let ly = (py - gy).abs();
                            let box_sdf = lx.max(ly) - half;
                            let dot = 1.0 - smoothstep(-0.7 * k, 0.7 * k, box_sdf);
                            let base_a = 0.28 + energy * 1.55;
                            (
                                dot * base_a * breathe,
                                dot * (cell_ring * 0.24 + cell_spot * 0.14),
                                (-d / (135.0 * k)).exp() * 0.18,
                            )
                        }
                        AnimStyle::MatrixRain => {
                            // Subtle emerald ambient wash + cursor glow behind
                            // crisp falling monospace glyph columns drawn on top.
                            lc = [0.22, 0.91, 0.45, 0.30];
                            gc = [0.16, 0.82, 0.38, 0.46];
                            let spot = (-d / (170.0 * k)).exp();
                            let scan = 0.88 + 0.12 * (py * 0.9).sin();
                            let fill = (0.045 * scan + ring * 0.08) * (1.0 - (py / hf) * 0.25);
                            (0.0, fill, spot * 0.22)
                        }
                        AnimStyle::WarpGrid => {
                            // 3D perspective horizon grid scrolling gently forward
                            // with cursor-reactive horizon shift & cyan-blue glow.
                            lc = [0.35, 0.78, 0.98, 0.34];
                            gc = [0.25, 0.65, 1.0, 0.56];
                            let nx = (px - cx) / (wf * 0.5).max(1.0);
                            let horizon = 0.36 + (origin.1 / hf.max(1.0) - 0.5) * 0.08;
                            let ny = py / hf.max(1.0);
                            let dy_h = ny - horizon;
                            let h_glow = (-(dy_h / 0.085).powi(2)).exp();
                            let spot = (-d / (165.0 * k)).exp();
                            if dy_h > 0.008 {
                                let z = 0.34 / dy_h;
                                let u = nx * z;
                                let v = z + t * 1.45;
                                let fu = fract(u * 0.95);
                                let fv = fract(v * 0.55);
                                let lw = (0.032 + dy_h * 0.035).clamp(0.025, 0.065);
                                let lu = 1.0 - smoothstep(0.0, lw, fu.min(1.0 - fu));
                                let lv = 1.0 - smoothstep(0.0, lw, fv.min(1.0 - fv));
                                let depth_fade = (dy_h / 0.65).clamp(0.0, 1.0).powf(0.65);
                                let side_fade = (1.0 - (nx.abs() * 0.58).clamp(0.0, 1.0)).powf(0.8);
                                let grid = lu.max(lv) * depth_fade * side_fade;
                                (
                                    grid * (1.25 + spot * 1.3 + ring * 1.2),
                                    h_glow * 0.22,
                                    h_glow * 0.26 + spot * 0.22,
                                )
                            } else {
                                // Subtle deep sky horizon glow + starlight shimmer
                                let star = hash2((px * 0.5).floor(), (py * 0.5).floor());
                                let twinkle = if star > 0.996 { 0.45 + 0.55 * (t * 2.5 + star * 50.0).sin() } else { 0.0 };
                                (twinkle, h_glow * 0.14, h_glow * 0.20 + spot * 0.14)
                            }
                        }
                        AnimStyle::Aurora => {
                            // Flowing organic multi-band northern lights curtains
                            // blending teal-mint & warm solar shimmer.
                            let nx = px / wf.max(1.0);
                            let ny = py / hf.max(1.0);
                            let wave1 = (nx * 4.2 + t * 0.48 + (ny * 2.5 - t * 0.22).sin() * 0.9).sin();
                            let wave2 = (nx * 6.8 - t * 0.36 + (nx * 2.1 + t * 0.3).cos() * 1.1).sin();
                            let curtain = ((wave1 * 0.6 + wave2 * 0.4) * 0.5 + 0.5).powf(1.65);
                            let band_y = (-(ny - (0.38 + wave1 * 0.14)) / 0.30).powi(2);
                            let band = (-band_y).exp();
                            let mix_t = (nx * 0.7 + wave2 * 0.3 + 0.5).clamp(0.0, 1.0);
                            lc = [
                                0.30 + mix_t * 0.28,
                                0.88 - mix_t * 0.16,
                                0.72 - mix_t * 0.18,
                                0.36,
                            ];
                            gc = [
                                0.22 + mix_t * 0.52,
                                0.86 - mix_t * 0.18,
                                0.66 - mix_t * 0.34,
                                0.56,
                            ];
                            let spot = (-d / (195.0 * k)).exp();
                            let streak = curtain * band;
                            (
                                streak * (0.45 + spot * 0.65),
                                streak * (0.48 + ring * 0.28),
                                streak * 0.32 + spot * 0.26,
                            )
                        }
                        AnimStyle::Ocean => {
                            // Rolling layered ocean swells with moonlit crests.
                            let nx = px / wf.max(1.0);
                            let ny = py / hf.max(1.0);
                            let w1 = (nx * 6.0 + t * 0.5 + (ny * 3.0).sin() * 1.2).sin();
                            let w2 =
                                (nx * 11.0 - t * 0.34 + (ny * 5.5 + t * 0.2).cos() * 0.9).sin();
                            let swell = (w1 * 0.6 + w2 * 0.4) * 0.5 + 0.5;
                            let depth = ny;
                            lc = [
                                0.10 + swell * 0.10,
                                0.40 + swell * 0.28 + (1.0 - depth) * 0.10,
                                0.70 + swell * 0.28,
                                0.44,
                            ];
                            gc = [
                                0.16 + swell * 0.24,
                                0.56 + swell * 0.32,
                                0.88 + swell * 0.12,
                                0.58,
                            ];
                            let crest = smoothstep(0.72, 1.0, swell);
                            let spot = (-d / (190.0 * k)).exp();
                            (
                                crest * (0.34 + spot * 0.66),
                                swell * 0.10 + ring * 0.08,
                                spot * 0.28 + swell * 0.12 * breathe,
                            )
                        }
                        AnimStyle::Starfield => {
                            // Parallax star layers twinkling over deep indigo.
                            let nx = px / wf.max(1.0);
                            let ny = py / hf.max(1.0);
                            let mut star = 0.0_f32;
                            for (scale, drift, thresh) in
                                [(26.0_f32, 6.0_f32, 0.985), (44.0, -4.0, 0.990), (72.0, 2.5, 0.993)]
                            {
                                let gx = (px + t * drift) / scale;
                                let gy = (py + t * drift * 0.35) / scale;
                                let ix = gx.floor();
                                let iy = gy.floor();
                                let h = hash2(ix * 1.7 + scale, iy * 2.3 - scale);
                                if h > thresh {
                                    let fx = gx - ix - 0.5;
                                    let fy = gy - iy - 0.5;
                                    let dist = (fx * fx + fy * fy).sqrt();
                                    let tw = 0.55 + 0.45 * (t * 3.0 + h * 100.0).sin();
                                    star = star.max((1.0 - smoothstep(0.0, 0.17, dist)) * tw);
                                }
                            }
                            lc = [0.16, 0.20, 0.42, 0.40];
                            gc = [0.30, 0.38, 0.72, 0.55];
                            let neb = (((nx * 3.1 + t * 0.05).sin()
                                * (ny * 2.4 - t * 0.04).cos())
                                * 0.5
                                + 0.5)
                                * 0.35;
                            let spot = (-d / (230.0 * k)).exp();
                            (
                                star * 1.4,
                                neb * 0.10 + ring * 0.06,
                                star * 0.9 + neb * 0.24 + spot * 0.16,
                            )
                        }
                        AnimStyle::Bokeh => {
                            // Drifting soft-focus light discs with a warm hue drift.
                            let hue = hash2(
                                ((px + t * 3.0) / 150.0).floor(),
                                ((py - t * 2.0) / 150.0).floor(),
                            );
                            lc = [
                                0.45 + hue * 0.45,
                                0.32 + (1.0 - hue) * 0.42,
                                0.55 + (1.0 - hue * 0.6) * 0.40,
                                0.42,
                            ];
                            gc = [
                                0.60 + hue * 0.40,
                                0.44 + (1.0 - hue) * 0.46,
                                0.66 + (1.0 - hue * 0.5) * 0.34,
                                0.60,
                            ];
                            let scale = 74.0 * k;
                            let mut discs = 0.0_f32;
                            for oy in -1..=1 {
                                for ox in -1..=1 {
                                    let gx = ((px + t * 9.0) / scale).floor() + ox as f32;
                                    let gy = ((py + t * 5.5) / scale).floor() + oy as f32;
                                    let h1 = hash2(gx * 3.7, gy * 1.9);
                                    let h2 = hash2(gx * 1.3 + 40.0, gy * 5.1 + 17.0);
                                    let dxp = (gx + 0.15 + 0.7 * h1) * scale - t * 9.0;
                                    let dyp = (gy + 0.15 + 0.7 * h2) * scale - t * 5.5;
                                    let rr = (0.10 + 0.16 * h1) * scale;
                                    let dd = ((px - dxp).powi(2) + (py - dyp).powi(2)).sqrt();
                                    let disc = 1.0 - smoothstep(rr * 0.55, rr, dd);
                                    discs = discs.max(disc * (0.35 + 0.65 * h2));
                                }
                            }
                            let spot = (-d / (200.0 * k)).exp();
                            (
                                0.0,
                                discs * 0.34 + spot * 0.10,
                                discs * 0.55 * breathe + spot * 0.24,
                            )
                        }
                        AnimStyle::Nebula => {
                            // Layered drifting interstellar gas with a bright core.
                            let nx = px / wf.max(1.0);
                            let ny = py / hf.max(1.0);
                            let n1 = ((nx * 3.4 + t * 0.06).sin() * (ny * 2.7 - t * 0.05).cos()
                                + (nx * 6.1 - t * 0.04).cos() * (ny * 5.3 + t * 0.03).sin())
                                * 0.25
                                + 0.5;
                            let n2 = ((nx * 9.0 - t * 0.08).sin() * (ny * 7.6 + t * 0.07).cos())
                                * 0.5
                                + 0.5;
                            let gas = (n1 * 0.7 + n2 * 0.3).clamp(0.0, 1.0);
                            let core = 1.0 - smoothstep(0.0, diag * 0.6, d);
                            lc = [
                                0.34 + gas * 0.34,
                                0.16 + gas * 0.22,
                                0.52 + gas * 0.36,
                                0.40,
                            ];
                            gc = [
                                0.62 + core * 0.36,
                                0.30 + core * 0.44,
                                0.86 + core * 0.14,
                                0.58,
                            ];
                            let spot = (-d / (210.0 * k)).exp();
                            let fil = smoothstep(0.55, 0.92, gas);
                            (
                                fil * (0.30 + spot * 0.60),
                                gas * 0.16 + ring * 0.08,
                                fil * 0.34 * breathe + spot * 0.30,
                            )
                        }
                    };

                    let ra = (line_a * lc[3] + (glow_a + fill_a) * gc[3]).clamp(0.0, 1.0)
                        * kk
                        * corner_mask;
                    if ra <= 0.001 {
                        pixels.push(Color32::TRANSPARENT);
                    } else {
                        let inv = ra / corner_mask;
                        let r = (lc[0] * line_a * lc[3] + gc[0] * (glow_a + fill_a) * gc[3]) / inv;
                        let gr = (lc[1] * line_a * lc[3] + gc[1] * (glow_a + fill_a) * gc[3]) / inv;
                        let b = (lc[2] * line_a * lc[3] + gc[2] * (glow_a + fill_a) * gc[3]) / inv;
                        pixels.push(Color32::from_rgba_unmultiplied(
                            (r.clamp(0.0, 1.0) * 255.0) as u8,
                            (gr.clamp(0.0, 1.0) * 255.0) as u8,
                            (b.clamp(0.0, 1.0) * 255.0) as u8,
                            (ra * 255.0) as u8,
                        ));
                    }
                }
            }
            let bytes: Vec<u8> = pixels.iter().flat_map(|c| c.to_array()).collect();
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &bytes);
            if let Some(tex) = &mut self.tex {
                tex.set(image, TextureOptions::LINEAR);
            } else {
                self.tex = Some(ui.ctx().load_texture("hive-comb", image, TextureOptions::LINEAR));
            }
            // Frost snapshot: a 1/6-resolution copy that glass tiles paint
            // stretched behind their translucent tint (never opaque black).
            if now - self.blur_last >= 0.12 {
                let ds = 6usize;
                let bw = (w / ds).max(1);
                let bh = (h / ds).max(1);
                let mut bbuf = Vec::with_capacity(bw * bh * 4);
                for by in 0..bh {
                    for bx in 0..bw {
                        let (mut r, mut g, mut b, mut a, mut n) =
                            (0u32, 0u32, 0u32, 0u32, 0u32);
                        for yy in (by * ds)..((by + 1) * ds).min(h) {
                            for xx in (bx * ds)..((bx + 1) * ds).min(w) {
                                let c = pixels[yy * w + xx];
                                r += c.r() as u32;
                                g += c.g() as u32;
                                b += c.b() as u32;
                                a += c.a() as u32;
                                n += 1;
                            }
                        }
                        let n = n.max(1);
                        bbuf.push((r / n) as u8);
                        bbuf.push((g / n) as u8);
                        bbuf.push((b / n) as u8);
                        bbuf.push((a / n) as u8);
                    }
                }
                let bimg = egui::ColorImage::from_rgba_unmultiplied([bw, bh], &bbuf);
                if let Some(tex) = &mut self.blur_tex {
                    tex.set(bimg, TextureOptions::LINEAR);
                } else {
                    self.blur_tex =
                        Some(ui.ctx().load_texture("hive-comb-blur", bimg, TextureOptions::LINEAR));
                }
                self.blur_last = now;
            }
            self.last = now;
            self.sig = sig;
        }
        self.tex.as_ref().map(|tex| tex.id())
    }

    /// Rounded variant used by the Control Center preview strip.
    /// Blurred backdrop frost for `rect`, UV-mapped inside `content`.
    fn frost(&self, rect: Rect, content: Rect) -> Option<(egui::TextureId, Rect)> {
        let tex = self.blur_tex.as_ref()?;
        let full = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        Some((tex.id(), uv_in(content, rect, full)))
    }

    fn paint_round(&mut self, ui: &Ui, rect: Rect, style: CombStyle, cr: egui::CornerRadius) {
        if let Some(id) = self.ensure_tex(ui, rect, style) {
            ui.painter().add(
                egui::epaint::RectShape::filled(rect, cr, Color32::WHITE)
                    .with_texture(id, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))),
            );
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }

    fn paint(&mut self, ui: &Ui, rect: Rect, style: CombStyle) {
        let _ = self.ensure_tex(ui, rect, style);
        if let Some(tex) = &self.tex {
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        let t = self.phase;

        // Crisp high-DPI vector overlay for the Particle Array constellation.
        if style.mode == AnimStyle::Particles {
            let painter = ui.painter();
            let w = rect.width();
            let h = rect.height();
            let diag = (w * w + h * h).sqrt();
            let tt = fract(t / 4.5);
            let ring_radius = tt * diag * 0.75;
            let pulse_k = if style.pulse_enabled { 1.0 } else { 0.0 };
            let origin_pos = Pos2::new(rect.left() + style.origin.0, rect.top() + style.origin.1);
            let positions: Vec<(Pos2, f32, f32)> = self
                .particles
                .iter()
                .filter_map(|p| {
                    let drift_x = (t * p.speed + p.phase).sin() * 3.5;
                    let drift_y = (t * p.speed * 0.8 + p.phase * 1.3).cos() * 3.5;
                    let lx = p.nx * w + drift_x;
                    let ly = p.ny * h + drift_y;
                    let sdf = bottom_rounded_rect_sdf(lx, ly, w, h, style.bottom_radius);
                    if sdf > -5.0 {
                        return None;
                    }
                    let pos = Pos2::new(rect.left() + lx, rect.top() + ly);
                    let d = (pos - origin_pos).length();
                    let ring = (-((d - ring_radius) / 68.0).powi(2)).exp() * (1.0 - tt) * pulse_k;
                    let prox = (-d / 150.0).exp();
                    let energy = (prox * 0.9 + ring * 1.15).clamp(0.0, 1.3);
                    Some((pos, p.size, energy))
                })
                .collect();

            let max_link = 92.0_f32;
            let max_link_sq = max_link * max_link;
            for i in 0..positions.len() {
                let (pi, _, ei) = positions[i];
                for j in (i + 1)..positions.len() {
                    let (pj, _, ej) = positions[j];
                    let dist_sq = (pi - pj).length_sq();
                    if dist_sq < max_link_sq {
                        let dist = dist_sq.sqrt();
                        let fade = 1.0 - dist / max_link;
                        let e = (ei + ej) * 0.5;
                        let a = ((0.045 + e * 0.34) * fade * style.strength).clamp(0.0, 1.0);
                        painter.line_segment(
                            [pi, pj],
                            Stroke::new(0.9 + e * 0.5, rgba(0xFFB95F, a)),
                        );
                    }
                }
            }
            for (pos, size, e) in positions {
                if e > 0.12 {
                    painter.circle_filled(
                        pos,
                        size + e * 4.5,
                        rgba(0xFF9E2E, (e * 0.12 * style.strength).clamp(0.0, 1.0)),
                    );
                }
                painter.circle_filled(
                    pos,
                    size + e * 0.9,
                    rgba(0xFFD08A, ((0.28 + e * 0.56) * style.strength).clamp(0.0, 1.0)),
                );
            }
        }

        // Crisp monospace falling code columns for Matrix Rain.
        if style.mode == AnimStyle::MatrixRain {
            const GLYPHS: &[u8] = b"0123456789ABCDEF+-*/=<>#$%&@";
            let painter = ui.painter();
            let w = rect.width();
            let h = rect.height();
            let col_step = 16.0_f32;
            let row_step = 13.5_f32;
            let cols = (w / col_step).floor() as usize;
            let rows = (h / row_step).ceil() as usize + 1;
            let origin_pos = Pos2::new(rect.left() + style.origin.0, rect.top() + style.origin.1);
            let mono_font = FontId::new(11.0, FontFamily::Monospace);

            for c in 0..cols {
                let cf = c as f32;
                let col_speed = 4.2 + hash2(cf, 3.7) * 5.8;
                let trail_len = 9.0 + hash2(cf, 11.3) * 14.0;
                let span = rows as f32 + trail_len + 6.0;
                let offset = hash2(cf, 27.1) * span;
                let head = (t * col_speed + offset) % span;
                let lx = (cf + 0.5) * col_step;

                for step in 0..(trail_len as usize) {
                    let ry = head - step as f32;
                    let r_idx = ry.floor();
                    if r_idx < 0.0 || r_idx >= rows as f32 {
                        continue;
                    }
                    let ly = (r_idx + 0.5) * row_step;
                    if ly > h - 2.0 {
                        continue;
                    }
                    let sdf = bottom_rounded_rect_sdf(lx, ly, w, h, style.bottom_radius);
                    if sdf > -5.0 {
                        continue;
                    }
                    let pos = Pos2::new(rect.left() + lx, rect.top() + ly);
                    let prox = (-(pos - origin_pos).length() / 135.0).exp();
                    let fade = (1.0 - step as f32 / trail_len).powf(1.55);
                    let flicker = 0.78 + 0.22 * hash2(cf + (t * 6.0).floor(), r_idx * 1.9);
                    let a = ((fade * flicker * 0.85 + prox * 0.28 * fade) * style.strength).clamp(0.0, 1.0);
                    if a < 0.03 {
                        continue;
                    }
                    let g_seed = hash2(cf * 5.3 + r_idx * 13.7, (t * 3.5 + cf).floor());
                    let ch = GLYPHS[(g_seed * GLYPHS.len() as f32) as usize % GLYPHS.len()] as char;
                    let mut buf = [0u8; 4];
                    let s = ch.encode_utf8(&mut buf);
                    let color = if step == 0 {
                        Color32::from_rgba_unmultiplied(216, 255, 228, (a * 255.0) as u8)
                    } else if step == 1 {
                        Color32::from_rgba_unmultiplied(110, 245, 152, (a * 255.0) as u8)
                    } else {
                        Color32::from_rgba_unmultiplied(44, 212, 102, (a * 255.0) as u8)
                    };
                    painter.text(pos, Align2::CENTER_CENTER, s, mono_font.clone(), color);
                }
            }
        }

        // Crisp twinkling stars, shooting meteors, and drifting sakura petals
        // for the live Anime Sky backdrop.
        if style.mode == AnimStyle::Anime {
            let painter = ui.painter();
            let w = rect.width();
            let h = rect.height();
            let origin_pos = Pos2::new(rect.left() + style.origin.0, rect.top() + style.origin.1);

            // Twinkling anime stars in the upper twilight sky
            for i in 0..56 {
                let fi = i as f32;
                let lx = hash2(fi, 2.3) * w;
                let ly = hash2(fi, 7.9) * h * 0.68;
                let sdf = bottom_rounded_rect_sdf(lx, ly, w, h, style.bottom_radius);
                if sdf > -4.0 {
                    continue;
                }
                let tw = 0.40 + 0.60 * (t * (1.2 + hash2(fi, 11.7) * 2.2) + fi * 1.9).sin().abs();
                let a = (tw * 0.85 * style.strength).clamp(0.0, 1.0);
                let pos = Pos2::new(rect.left() + lx, rect.top() + ly);
                let col = if i % 5 == 0 {
                    Color32::from_rgba_unmultiplied(255, 224, 240, (a * 255.0) as u8)
                } else if i % 3 == 0 {
                    Color32::from_rgba_unmultiplied(208, 232, 255, (a * 255.0) as u8)
                } else {
                    Color32::from_rgba_unmultiplied(255, 252, 245, (a * 255.0) as u8)
                };
                if i % 7 == 0 {
                    // 4-point diamond star flare
                    let s = 2.6 + tw * 2.6;
                    painter.line_segment(
                        [pos + Vec2::new(-s, 0.0), pos + Vec2::new(s, 0.0)],
                        Stroke::new(0.95_f32, col),
                    );
                    painter.line_segment(
                        [pos + Vec2::new(0.0, -s), pos + Vec2::new(0.0, s)],
                        Stroke::new(0.95_f32, col),
                    );
                } else {
                    painter.circle_filled(pos, 0.9 + tw * 0.9, col);
                }
            }

            // Sweeping diagonal shooting-star meteors ("Your Name" vibe)
            for m in 0..3 {
                let fm = m as f32;
                let period = 5.6 + fm * 2.3;
                let local_t = (t + fm * 2.7) % period;
                let active_dur = 1.15;
                if local_t > active_dur {
                    continue;
                }
                let p = local_t / active_dur;
                let start_x = w * (0.18 + fm * 0.28);
                let start_y = h * (0.04 + (fm % 2.0) * 0.09);
                let dir = Vec2::new(1.0, 0.56).normalized();
                let dist = p * (w * 0.62);
                let head = Vec2::new(start_x, start_y) + dir * dist;
                let tail_len = 86.0 * (1.0 - (p - 0.5).abs() * 0.9);
                let fade = (p * PI).sin().clamp(0.0, 1.0) * style.strength.clamp(0.0, 1.5);
                if bottom_rounded_rect_sdf(head.x, head.y, w, h, style.bottom_radius) > -4.0 {
                    continue;
                }
                let head_pos = Pos2::new(rect.left() + head.x, rect.top() + head.y);
                for seg in 0..8 {
                    let s0 = seg as f32 / 8.0;
                    let s1 = (seg + 1) as f32 / 8.0;
                    let p0 = head_pos - dir * (tail_len * s0);
                    let p1 = head_pos - dir * (tail_len * s1);
                    let seg_a = ((1.0 - s0).powi(2) * 0.85 * fade).clamp(0.0, 1.0);
                    let col = if seg < 2 {
                        Color32::from_rgba_unmultiplied(245, 250, 255, (seg_a * 255.0) as u8)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 198, 224, (seg_a * 255.0) as u8)
                    };
                    painter.line_segment([p0, p1], Stroke::new(2.1 * (1.0 - s0 * 0.7), col));
                }
                painter.circle_filled(
                    head_pos,
                    2.6,
                    Color32::from_rgba_unmultiplied(255, 255, 255, (fade.clamp(0.0, 1.0) * 245.0) as u8),
                );
            }

            // Drifting sakura (cherry blossom) petals with gentle cursor breeze
            for i in 0..30 {
                let fi = i as f32;
                let fall_speed = 18.0 + hash2(fi, 4.1) * 24.0;
                let drift_speed = 11.0 + hash2(fi, 9.7) * 14.0;
                let base_x = hash2(fi, 15.3) * (w + 60.0) - 30.0;
                let base_y = hash2(fi, 21.9) * (h + 40.0) - 20.0;
                let mut lx = (base_x + t * drift_speed + (t * 0.9 + fi).sin() * 18.0)
                    .rem_euclid(w + 40.0)
                    - 20.0;
                let ly = (base_y + t * fall_speed).rem_euclid(h + 30.0) - 15.0;

                // Soft breeze deflection near mouse cursor
                let raw_pos = Pos2::new(rect.left() + lx, rect.top() + ly);
                let delta = raw_pos - origin_pos;
                let dist = delta.length();
                let breeze = (-dist / 95.0).exp();
                if dist > 1.0 {
                    lx += (delta.x / dist) * breeze * 22.0;
                }

                let sdf = bottom_rounded_rect_sdf(lx, ly, w, h, style.bottom_radius);
                if sdf > -4.0 {
                    continue;
                }
                let pos = Pos2::new(rect.left() + lx, rect.top() + ly);
                let angle = t * (0.9 + hash2(fi, 33.1) * 1.1) + fi * 2.1;
                let tumble = (t * (1.4 + hash2(fi, 47.3)) + fi).cos().abs().max(0.28);
                let size = 3.6 + hash2(fi, 59.1) * 3.0;
                let ux = Vec2::new(angle.cos(), angle.sin()) * size;
                let uy = Vec2::new(-angle.sin(), angle.cos()) * (size * 0.62 * tumble);
                let petal = vec![
                    pos + ux * 1.15,
                    pos + ux * 0.3 + uy * 0.95,
                    pos - ux * 0.65 + uy * 0.72,
                    pos - ux * 1.05,
                    pos - ux * 0.65 - uy * 0.72,
                    pos + ux * 0.3 - uy * 0.95,
                ];
                let a = ((0.64 + breeze * 0.30) * style.strength).clamp(0.0, 1.0);
                let col = if i % 2 == 0 {
                    Color32::from_rgba_unmultiplied(255, 198, 219, (a * 255.0) as u8)
                } else {
                    Color32::from_rgba_unmultiplied(255, 160, 196, (a * 255.0) as u8)
                };
                painter.add(egui::Shape::convex_polygon(petal, col, Stroke::NONE));
            }
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
}

fn comb_from_palette(
    mode: AnimStyle,
    p: &Palette,
    origin: (f32, f32),
    strength: f32,
    speed: f32,
    pulse_enabled: bool,
) -> CombStyle {
    CombStyle {
        mode,
        line: [
            p.comb_line.r() as f32 / 255.0,
            p.comb_line.g() as f32 / 255.0,
            p.comb_line.b() as f32 / 255.0,
            p.comb_line.a() as f32 / 255.0,
        ],
        glow: [
            p.comb_glow.r() as f32 / 255.0,
            p.comb_glow.g() as f32 / 255.0,
            p.comb_glow.b() as f32 / 255.0,
            p.comb_glow.a() as f32 / 255.0,
        ],
        strength,
        speed,
        pulse_enabled,
        origin,
        reveal_seconds: 1.8,
        bottom_radius: WIN_RADIUS,
    }
}

// ---------------------------------------------------------------------------
// macOS Control Center — Liquid Glass painting helpers
// ---------------------------------------------------------------------------

/// Classic ease-out-back overshoot used while bento tiles materialize.
fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Smooth quintic ease-in-out (smootherstep) for tab switches (0..1 -> 0..1).
/// Zero velocity and zero acceleration at both ends, so the slide starts and
/// settles without any visible hitch.
fn section_ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Row-staggered growth (0 → overshoot → 1) for tile `row`, `age` seconds
/// after the panel started opening (35 ms per row, 320 ms per tile).
fn tile_grow(age: f32, row: usize) -> f32 {
    let t = ((age - row as f32 * 0.035) / 0.32).clamp(0.0, 1.0);
    ease_out_back(t).clamp(0.0, 1.05)
}

/// Grow a tile about its own centre with a small upward settle.
fn grow_rect(r: Rect, g: f32) -> Rect {
    let k = 0.94 + 0.06 * g;
    let c = r.center() + Vec2::new(0.0, (1.0 - g) * 6.0);
    Rect::from_center_size(c, Vec2::new(r.width() * k, r.height() * k))
}

/// Materialize transform: scale `r` about the gear anchor and settle downward
/// into place — the macOS Tahoe popover "bento materialize" motion.
fn scale_about(r: Rect, origin: Pos2, s: f32, off: Vec2) -> Rect {
    Rect::from_min_max(
        origin + (r.min - origin) * s + off,
        origin + (r.max - origin) * s + off,
    )
}

/// Accent for the Settings main page. Classic mode keeps the active theme's
/// accent; glassic ("Glass in Settings") mode swaps any warm honey/amber
/// accent for a neutral silver so the double-layer cards stay honey-free.
fn settings_menu_accent(style: AnimStyle, glass_menu: bool) -> Color32 {
    let a = style.accent();
    if glass_menu && a.r() >= 0xE8 && a.g() >= 0x88 && a.g() <= 0xDC && a.b() <= 0xB0 {
        rgb(0xD5D8E0)
    } else {
        a
    }
}

/// A Control Center card. Classic mode uses a flat near-black fill +
/// hairline rim; glassic mode uses a frosted glass outer card with a
/// nested frosted inner card, both sampling the blurred backdrop like the
/// DSA Next / Update main card. `content` is kept for call-site
/// compatibility.
fn paint_glass_tile(
    painter: &egui::Painter,
    rect: Rect,
    cr: egui::CornerRadius,
    content: Rect,
    frost: Option<(TextureId, Rect)>,
    alpha: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    let _ = content;
    if glass_menu_on() {
        // Glassic Settings menu: double-layer frosted card (outer glass
        // shell + inset glass card), no honey tint and no opaque black fill.
        paint_glass(painter, rect, cr, frost, 0x18181B, 0.42, a, 0.0);
        painter.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.16), a)),
            egui::StrokeKind::Inside,
        );
        let inner = rect.shrink(4.0);
        let inner_cr = egui::CornerRadius::same(cr.nw.saturating_sub(4));
        // Keep the inner card's blur aligned with the same backdrop region
        // instead of stretching the outer card's frost sample.
        let inner_frost = frost.map(|(id, uv)| {
            let w = rect.width().max(1.0);
            let h = rect.height().max(1.0);
            let sx = ((inner.left() - rect.left()) / w).clamp(0.0, 1.0);
            let sy = ((inner.top() - rect.top()) / h).clamp(0.0, 1.0);
            let u = Rect::from_min_size(
                Pos2::new(uv.left() + uv.width() * sx, uv.top() + uv.height() * sy),
                Vec2::new(
                    uv.width() * (inner.width() / w).clamp(0.0, 1.0),
                    uv.height() * (inner.height() / h).clamp(0.0, 1.0),
                ),
            );
            (id, u)
        });
        paint_glass(painter, inner, inner_cr, inner_frost, 0x1C1C1E, 0.34, a, 0.0);
        painter.rect_stroke(
            inner,
            inner_cr,
            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.10), a)),
            egui::StrokeKind::Inside,
        );
        return;
    }
    // Contact shadow so the card lifts off the black popover.
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 3.0)),
        cr,
        with_alpha(rgba(0x000000, 0.35), a),
    );
    // Near-black card body.
    painter.rect_filled(rect, cr, with_alpha(rgba(0x26262B, 0.95), a));
    // Hairline rim.
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.10), a)),
        egui::StrokeKind::Inside,
    );
}

/// sRGB → premultiplied, which is what `epaint::Vertex` stores.
fn premul(c: Color32) -> Color32 {
    let a = c.a() as u32;
    Color32::from_rgba_premultiplied(
        ((c.r() as u32 * a) / 255) as u8,
        ((c.g() as u32 * a) / 255) as u8,
        ((c.b() as u32 * a) / 255) as u8,
        c.a(),
    )
}

/// Outline of a rounded rect as a convex polygon (clockwise, y-down), so a
/// gradient can respect the corners instead of spilling past them.
fn rounded_points(rect: Rect, cr: egui::CornerRadius, seg: usize) -> Vec<Pos2> {
    let arcs: [(f32, f32, f32, f32, f32); 4] = [
        (
            rect.left() + cr.nw as f32,
            rect.top() + cr.nw as f32,
            cr.nw as f32,
            180.0,
            270.0,
        ),
        (
            rect.right() - cr.ne as f32,
            rect.top() + cr.ne as f32,
            cr.ne as f32,
            270.0,
            360.0,
        ),
        (
            rect.right() - cr.se as f32,
            rect.bottom() - cr.se as f32,
            cr.se as f32,
            0.0,
            90.0,
        ),
        (
            rect.left() + cr.sw as f32,
            rect.bottom() - cr.sw as f32,
            cr.sw as f32,
            90.0,
            180.0,
        ),
    ];
    let mut pts: Vec<Pos2> = Vec::with_capacity(arcs.len() * (seg + 1));
    for (cx, cy, r, a0, a1) in arcs {
        for i in 0..=seg {
            let t = (a0 + (a1 - a0) * i as f32 / seg as f32).to_radians();
            pts.push(Pos2::new(cx + r * t.cos(), cy + r * t.sin()));
        }
    }
    pts
}

/// Rounded-rect vertical gradient (top → bottom). egui ships no gradient
/// API, so the Liquid Glass sheen is one convex fan mesh.
fn grad_rect(
    painter: &egui::Painter,
    rect: Rect,
    cr: egui::CornerRadius,
    top: Color32,
    bot: Color32,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let pts = rounded_points(rect, cr, 7);
    if pts.len() < 3 {
        return;
    }
    let h = rect.height().max(1.0);
    let shade = |y: f32| {
        let t = ((y - rect.top()) / h).clamp(0.0, 1.0);
        premul(Color32::from_rgba_unmultiplied(
            (top.r() as f32 + (bot.r() as f32 - top.r() as f32) * t).round() as u8,
            (top.g() as f32 + (bot.g() as f32 - top.g() as f32) * t).round() as u8,
            (top.b() as f32 + (bot.b() as f32 - top.b() as f32) * t).round() as u8,
            (top.a() as f32 + (bot.a() as f32 - top.a() as f32) * t).round() as u8,
        ))
    };
    let c = rect.center();
    let mut m = egui::epaint::Mesh::default();
    m.vertices.push(egui::epaint::Vertex {
        pos: c,
        uv: Pos2::new(0.5, 0.5),
        color: shade(c.y),
    });
    for p in &pts {
        m.vertices.push(egui::epaint::Vertex {
            pos: *p,
            uv: Pos2::new(0.5, 0.5),
            color: shade(p.y),
        });
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.indices.extend_from_slice(&[0, i + 1, (i + 1) % n + 1]);
    }
    painter.add(egui::epaint::Shape::Mesh(m.into()));
}

/// Map `rect` into the texture UV that `cover`es `content` — used to sample
/// the blurred backdrop frost through a smaller glass shape.
fn uv_in(content: Rect, rect: Rect, cover: Rect) -> Rect {
    let w = content.width().max(1.0);
    let h = content.height().max(1.0);
    let u0 = (rect.left() - content.left()) / w;
    let v0 = (rect.top() - content.top()) / h;
    let u1 = (rect.right() - content.left()) / w;
    let v1 = (rect.bottom() - content.top()) / h;
    Rect::from_min_max(
        Pos2::new(cover.left() + u0 * cover.width(), cover.top() + v0 * cover.height()),
        Pos2::new(cover.left() + u1 * cover.width(), cover.top() + v1 * cover.height()),
    )
}

/// One piece of Liquid Glass, bottom → top:
/// contact shadow → backdrop frost → tint → white wash → top-down sheen →
/// specular rim (bright top edge, softer ring, bottom reflection).
/// `frost` is `(texture, uv)` of the blurred backdrop, or `None` for the
/// tint-only fallback (Apple's reduced-transparency behaviour).
fn paint_glass(
    painter: &egui::Painter,
    rect: Rect,
    cr: egui::CornerRadius,
    frost: Option<(egui::TextureId, Rect)>,
    body: u32,
    body_a: f32,
    alpha: f32,
    lift: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    let gl = glass_level();
    // Depth: lift off whatever sits behind it. `lift` 0 = the shape is nested
    // inside other glass, where a halo would read as dirt.
    if lift > 0.0 {
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 3.0)),
            cr,
            with_alpha(rgba(0x000000, 0.38), a * lift),
        );
    }
    // Frost — the blurred backdrop refracting through the pane.
    if let Some((id, uv)) = frost {
        let fa = (gl.clamp(0.0, 1.0) * a).clamp(0.0, 1.0);
        if fa > 0.001 {
            let fcol = if fa >= 0.999 {
                Color32::WHITE
            } else {
                Color32::from_white_alpha((fa * 255.0).round() as u8)
            };
            painter.add(egui::epaint::RectShape::filled(rect, cr, fcol).with_texture(id, uv));
        }
    }
    // Tint + white wash = the thickness of the glass.
    let tint_a = (body_a * (0.5 + 0.5 * gl)).clamp(0.0, 1.0);
    painter.rect_filled(rect, cr, with_alpha(rgba(body, tint_a), a));
    painter.rect_filled(
        rect,
        cr,
        with_alpha(rgba(0xFFFFFF, 0.07 * gl.min(2.0)), a),
    );
    // Sheen: bright along the top, gone by ~55% down.
    grad_rect(
        painter,
        rect,
        cr,
        with_alpha(rgba(0xFFFFFF, 0.15 * gl.min(2.0)), a),
        with_alpha(rgba(0xFFFFFF, 0.0), a),
    );
    // Specular rim: faint full ring, then a strong top edge and a soft
    // bottom reflection (the inset-shadow recipe from the CSS guides).
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(
            1.0_f32,
            with_alpha(rgba(0xFFFFFF, 0.18 * gl.min(2.0)), a),
        ),
        egui::StrokeKind::Inside,
    );
    let rx = (cr.nw as f32) + 3.0;
    painter.line_segment(
        [
            Pos2::new(rect.left() + rx, rect.top() + 0.5),
            Pos2::new(rect.right() - rx, rect.top() + 0.5),
        ],
        Stroke::new(
            1.0_f32,
            with_alpha(rgba(0xFFFFFF, 0.50 * gl.min(1.6)), a),
        ),
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + rx, rect.bottom() - 0.5),
            Pos2::new(rect.right() - rx, rect.bottom() - 0.5),
        ],
        Stroke::new(
            1.0_f32,
            with_alpha(rgba(0xFFFFFF, 0.26 * gl.min(1.6)), a),
        ),
    );
}

/// Text with a soft dark shadow so it stays legible on bright glass.
fn glass_text(
    painter: &egui::Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    font_id: FontId,
    color: Color32,
    alpha: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    painter.text(
        pos + Vec2::new(0.0, 1.0),
        align,
        text,
        font_id.clone(),
        with_alpha(rgba(0x000000, 0.55), a),
    );
    painter.text(pos, align, text, font_id, with_alpha(color, a));
}

// --- vector glyphs for the connectivity module and sliders ----------------

fn paint_icon_crosshair(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(c, r, Stroke::new(1.3_f32, color));
    painter.line_segment(
        [c + Vec2::new(-r - 2.6, 0.0), c + Vec2::new(-r * 0.5, 0.0)],
        Stroke::new(1.3_f32, color),
    );
    painter.line_segment(
        [c + Vec2::new(r * 0.5, 0.0), c + Vec2::new(r + 2.6, 0.0)],
        Stroke::new(1.3_f32, color),
    );
    painter.line_segment(
        [c + Vec2::new(0.0, -r - 2.6), c + Vec2::new(0.0, -r * 0.5)],
        Stroke::new(1.3_f32, color),
    );
    painter.line_segment(
        [c + Vec2::new(0.0, r * 0.5), c + Vec2::new(0.0, r + 2.6)],
        Stroke::new(1.3_f32, color),
    );
    painter.circle_filled(c, 1.4, color);
}

fn paint_icon_wave(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let mut pts = Vec::with_capacity(21);
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        pts.push(Pos2::new(
            c.x + (t - 0.5) * 2.0 * r,
            c.y - (t * TAU * 1.5).sin() * r * 0.62,
        ));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.4_f32, color)));
}

fn paint_icon_theme(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(c, r, Stroke::new(1.3_f32, color));
    painter.circle_filled(Pos2::new(c.x - r * 0.34, c.y - r * 0.34), r * 0.34, color);
}

fn paint_icon_sun(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(c, r * 0.52, Stroke::new(1.4_f32, color));
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let d = Vec2::new(a.cos(), a.sin());
        painter.line_segment(
            [c + d * (r * 0.74), c + d * r],
            Stroke::new(1.3_f32, color),
        );
    }
}

fn paint_icon_speed(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(c, r, Stroke::new(1.3_f32, color));
    painter.line_segment(
        [c, c + Vec2::new(r * 0.52, -r * 0.52)],
        Stroke::new(1.4_f32, color),
    );
    painter.circle_filled(c, 1.5, color);
}

fn paint_icon_play(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    painter.add(egui::Shape::convex_polygon(
        vec![
            c + Vec2::new(-r * 0.42, -r * 0.6),
            c + Vec2::new(-r * 0.42, r * 0.6),
            c + Vec2::new(r * 0.66, 0.0),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Truncate a file stem so it fits a Control Center column.
fn truncate_label(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

/// Reserved for optional macOS-style floating shadow rendering; the window
/// itself stays tightly sized to its visible card so it never reserves an
/// invisible drop-shadow margin around the native bounds.
#[allow(dead_code)]
fn paint_tahoe_shadow(painter: &egui::Painter, rect: Rect, radius: f32) {
    // (spread, dy, alpha) from outermost ambient halo to tight contact rim
    let layers: [(f32, f32, f32); 10] = [
        (22.0, 12.0, 0.035),
        (18.0, 10.0, 0.045),
        (14.0, 8.0, 0.055),
        (11.0, 6.5, 0.068),
        (8.5, 5.0, 0.080),
        (6.0, 3.8, 0.095),
        (4.0, 2.6, 0.110),
        (2.5, 1.6, 0.125),
        (1.2, 0.8, 0.150),
        (0.4, 0.2, 0.180),
    ];
    for (spread, dy, alpha) in layers {
        let shadow_rect = rect.expand(spread).translate(Vec2::new(0.0, dy));
        painter.rect_filled(
            shadow_rect,
            egui::CornerRadius::same((radius + spread * 0.65).round() as u8),
            rgba(0x000000, alpha),
        );
    }
}

/// Draw a crisp vector macOS-style Settings gear icon rotated by `angle`.
fn paint_gear_icon(painter: &egui::Painter, center: Pos2, radius: f32, angle: f32, color: Color32) {
    let teeth = 8;
    let inner_r = radius * 0.68;
    let outer_r = radius;
    let tooth_half = 0.20_f32;
    let mut pts = Vec::with_capacity(teeth * 4);
    for i in 0..teeth {
        let base = angle + i as f32 * (TAU / teeth as f32);
        let a0 = base - tooth_half * 1.45;
        let a1 = base - tooth_half * 0.72;
        let a2 = base + tooth_half * 0.72;
        let a3 = base + tooth_half * 1.45;
        pts.push(center + Vec2::new(a0.cos() * inner_r, a0.sin() * inner_r));
        pts.push(center + Vec2::new(a1.cos() * outer_r, a1.sin() * outer_r));
        pts.push(center + Vec2::new(a2.cos() * outer_r, a2.sin() * outer_r));
        pts.push(center + Vec2::new(a3.cos() * inner_r, a3.sin() * inner_r));
    }
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.35_f32, color)));
    painter.circle_stroke(center, radius * 0.32, Stroke::new(1.35_f32, color));
}

/// Draw a download glyph: a downward arrow above a tray. When `phase` is
/// `Some(0..1)` the arrow loops from top to bottom for the Checking Update
/// state; `None` draws the resting icon.
fn paint_update_icon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
    phase: Option<f32>,
) {
    let r = radius;
    let stroke_w = 1.55_f32;
    let tray = Stroke::new(stroke_w, color);
    let left = center.x - r * 0.84;
    let right = center.x + r * 0.84;
    let tray_top = center.y + r * 0.42;
    let tray_bottom = center.y + r * 0.72;
    painter.line_segment([Pos2::new(left, tray_top), Pos2::new(left, tray_bottom)], tray);
    painter.line_segment(
        [Pos2::new(left, tray_bottom), Pos2::new(right, tray_bottom)],
        tray,
    );
    painter.line_segment(
        [Pos2::new(right, tray_bottom), Pos2::new(right, tray_top)],
        tray,
    );

    let (dy, alpha) = match phase {
        Some(p) => {
            let p = p.clamp(0.0, 1.0);
            let dy = (-r * 0.55) + p * (r * 0.95);
            let alpha = if p < 0.14 {
                (p / 0.14).clamp(0.0, 1.0)
            } else if p > 0.82 {
                ((1.0 - p) / 0.18).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (dy, alpha)
        }
        None => (0.0, 1.0),
    };
    let arrow = Stroke::new(stroke_w, with_alpha(color, alpha));
    let cx = center.x;
    let top = center.y - r * 0.68 + dy;
    let tip = center.y + r * 0.28 + dy;
    let head = center.y - r * 0.10 + dy;
    painter.line_segment([Pos2::new(cx, top), Pos2::new(cx, tip)], arrow);
    painter.line_segment([Pos2::new(cx - r * 0.46, head), Pos2::new(cx, tip)], arrow);
    painter.line_segment([Pos2::new(cx + r * 0.46, head), Pos2::new(cx, tip)], arrow);
}

/// Apply alpha multiplier to a Color32.
fn with_alpha(c: Color32, mul: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        ((c.a() as f32) * mul.clamp(0.0, 1.0)).round() as u8,
    )
}

/// Icon drawn inside a Control Center capsule slider track.
#[derive(Clone, Copy)]
enum SliderIcon {
    Sun,
    Speed,
}

/// Capsule slider content. The caller paints the Liquid Glass tile first —
/// this only draws label, readout, and the track with the icon inside it.
fn paint_cc_slider(
    ui: &Ui,
    id: impl std::hash::Hash,
    rect: Rect,
    label: &str,
    readout: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    alpha: f32,
    icon: SliderIcon,
) {
    let painter = ui.painter();
    glass_text(
        painter,
        Pos2::new(rect.left() + 12.0, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        label,
        font(11.0, Weight::SemiBold),
        rgb(0xEDE6DD),
        alpha,
    );
    glass_text(
        painter,
        Pos2::new(rect.right() - 12.0, rect.top() + 13.0),
        Align2::RIGHT_CENTER,
        readout,
        font(10.5, Weight::Medium),
        rgb(0xC9C5BF),
        alpha,
    );

    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 24.0),
        Pos2::new(rect.right() - 10.0, rect.bottom() - 8.0),
    );
    let track_cr = egui::CornerRadius::same(8);
    let resp = ui.interact(track, ui.id().with(id), Sense::click_and_drag());
    if (resp.dragged() || resp.clicked()) && alpha > 0.6 {
        if let Some(p) = resp.interact_pointer_pos() {
            let t = ((p.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
            *value = min + t * (max - min);
        }
    }
    if resp.hovered() && alpha > 0.6 {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let frac = ((*value - min) / (max - min)).clamp(0.0, 1.0);
    painter.rect_filled(track, track_cr, with_alpha(rgba(0x0E0E14, 0.42), alpha));
    let fill_w = (track.width() * frac).max(17.0).min(track.width());
    let fill_rect = Rect::from_min_size(track.min, Vec2::new(fill_w, track.height()));
    painter.rect_filled(fill_rect, track_cr, with_alpha(rgb(0xE8E6E3), 0.95 * alpha));

    // The glyph sits inside the track; the minimum fill always covers its
    // span, so it reads dark-on-light at every value.
    let icon_c = Pos2::new(track.left() + 11.0, track.center().y);
    let icon_col = with_alpha(rgb(0x2A2A2E), alpha);
    match icon {
        SliderIcon::Sun => paint_icon_sun(painter, icon_c, 4.8, icon_col),
        SliderIcon::Speed => paint_icon_speed(painter, icon_c, 5.2, icon_col),
    }

    // Crisp knob ring at the right tip of the fill (kept clear of the icon).
    if fill_w > 36.0 {
        let knob_x = (fill_rect.right() - 7.0).clamp(track.left() + 8.0, track.right() - 8.0);
        painter.circle_filled(
            Pos2::new(knob_x, track.center().y),
            5.6,
            with_alpha(rgb(0xFFFFFF), alpha),
        );
    }
}

/// Full-height glass shell for installed-WSA sections: an outer card only
/// 2dp wider than the standard 460px card, full-height inside the window
/// (leaving room for the footer and bottom tab pill), a full-inner-width
/// header card with star sparkles, and an inset body card. Returns
/// `(outer, body)` in screen coordinates.
fn paint_full_section_shell(
    painter: &egui::Painter,
    content_rect: Rect,
    offset: Vec2,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    header: &str,
) -> (Rect, Rect) {
    let a = alpha.clamp(0.0, 1.0);
    // Standard card is 460px wide; add 5dp on each side (470px total) while
    // keeping the full-height layout.
    let outer_w = 460.0 + 5.0 + 5.0;
    let outer = Rect::from_min_size(
        Pos2::new(content_rect.center().x - outer_w * 0.5, content_rect.top() + 14.0),
        Vec2::new(
            outer_w,
            (content_rect.bottom() - 82.0) - (content_rect.top() + 14.0),
        ),
    )
    .translate(offset);
    let outer_cr = egui::CornerRadius::same(18);
    paint_glass(painter, outer, outer_cr, frost(outer), 0x18181B, 0.42, a, 1.0);

    // Heading bar spanning the full inner width of the outer card, styled
    // exactly like the DSA Next Update page header bar: centered label and
    // three sparkle stars on each side.
    let head_font = font(11.5, Weight::SemiBold);
    let head_tw = painter
        .layout_no_wrap(header.to_owned(), head_font.clone(), rgb(0xFFFFFF))
        .size()
        .x;
    let head = Rect::from_min_max(
        Pos2::new(outer.left() + 12.0, outer.top() + 13.0),
        Pos2::new(outer.right() - 12.0, outer.top() + 41.0),
    );
    paint_glass(
        painter,
        head,
        egui::CornerRadius::same(12),
        frost(head),
        0x1C1C1E,
        0.46,
        a,
        0.0,
    );
    glass_text(
        painter,
        head.center(),
        Align2::CENTER_CENTER,
        header,
        head_font,
        rgb(0xFFFFFF),
        a,
    );
    let star_col = with_alpha(rgb(0xFFB95F), a);
    let hc = head.center();
    for side in [-1.0_f32, 1.0_f32] {
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (head_tw * 0.5 + 19.0), hc.y),
            4.6,
            star_col,
        );
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (head_tw * 0.5 + 36.0), hc.y - 3.5),
            2.5,
            star_col,
        );
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (head_tw * 0.5 + 49.0), hc.y + 4.0),
            1.7,
            star_col,
        );
    }

    let body = Rect::from_min_max(
        Pos2::new(outer.left() + 12.0, outer.top() + 53.0),
        Pos2::new(outer.right() - 12.0, outer.bottom() - 12.0),
    );
    let body_cr = egui::CornerRadius::same(12);
    paint_glass(painter, body, body_cr, frost(body), 0x1C1C1E, 0.34, a, 0.0);
    painter.rect_stroke(
        body,
        body_cr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.10), a)),
        egui::StrokeKind::Inside,
    );
    (outer, body)
}

/// Placeholder page for installed WSA sections (DSA Next / Apps List),
/// rendered inside the full-window double-layer glass shell.
/// Width of the separate settings navigation card and gap before the page
/// card. Kept in one place so the shell backdrop and the egui surface agree.
const DSA_SIDEBAR_W: f32 = 160.0;
const DSA_CARD_GAP: f32 = 10.0;

/// Full DSA settings surface inside the Hive shell: leaves the title bar,
/// footer and bottom tab pill untouched.
fn dsa_settings_panel_rect(content: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(content.left() + 14.0, content.top() + 10.0),
        Pos2::new(content.right() - 14.0, content.bottom() - 70.0),
    )
}

fn dsa_sidebar_card_rect(panel: Rect) -> Rect {
    Rect::from_min_size(panel.min, Vec2::new(DSA_SIDEBAR_W, panel.height()))
}

fn dsa_content_card_rect(panel: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(panel.left() + DSA_SIDEBAR_W + DSA_CARD_GAP, panel.top()),
        panel.max,
    )
}

fn paint_section_card(
    painter: &egui::Painter,
    content_rect: Rect,
    title: &str,
    subtitle: &str,
    meta: &[(&str, &str)],
    offset: Vec2,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
) {
    let a = alpha.clamp(0.0, 1.0);
    let (_outer, body) =
        paint_full_section_shell(painter, content_rect, offset, a, frost, title);
    if !subtitle.is_empty() {
        glass_text(
            painter,
            body.center(),
            Align2::CENTER_CENTER,
            subtitle,
            font(12.5, Weight::Regular),
            rgb(0x9A9691),
            a,
        );
    }
    if !meta.is_empty() {
        let sep_y = body.top() + 54.0;
        painter.line_segment(
            [
                Pos2::new(body.left() + 24.0, sep_y),
                Pos2::new(body.right() - 24.0, sep_y),
            ],
            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.14), a)),
        );
        for (i, (k, v)) in meta.iter().enumerate() {
            let y = sep_y + 26.0 + i as f32 * 24.0;
            glass_text(
                painter,
                Pos2::new(body.left() + 28.0, y),
                Align2::LEFT_CENTER,
                *k,
                font(11.5, Weight::Medium),
                rgb(0x9A9691),
                a,
            );
            glass_text(
                painter,
                Pos2::new(body.right() - 28.0, y),
                Align2::RIGHT_CENTER,
                *v,
                font(11.5, Weight::SemiBold),
                rgb(0xE8E8EA),
                a,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// WSA Settings helper (Windows-side Settings replication).
//
// Discovers the WSA install root through `Get-AppxPackage` and resolves the
// `DsaNext.exe` execution alias under `%LOCALAPPDATA%\Microsoft\WindowsApps`,
// then exposes two actions mirroring WSA's System settings UI:
//   * Open Files/APK   ->  DsaNext.exe /launch wsa://com.android.documentsui
//   * Screen Reader    ->  HKCU\Software\Microsoft\WSA\\ScreenReaderEnabled
//                          (DWORD 0/1), mirrored for DsaNext.exe.
// ---------------------------------------------------------------------------
mod wsa_settings {
    use std::ffi::c_void;
    use std::path::PathBuf;

    const KEY_READ: u32 = 0x20019;
    const KEY_QUERY_VALUE: u32 = 0x0001;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_DWORD: u32 = 4;
    const SW_SHOWNORMAL: i32 = 1;

    #[cfg(target_os = "windows")]
#[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            options: u32,
            sam: u32,
            result: *mut *mut c_void,
        ) -> i32;
        fn RegCreateKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            reserved: u32,
            class: *mut u16,
            options: u32,
            sam: u32,
            security: *const c_void,
            result: *mut *mut c_void,
            disposition: *mut u32,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: *mut c_void,
            name: *const u16,
            reserved: *mut u32,
            typ: *mut u32,
            data: *mut u8,
            cb: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hkey: *mut c_void,
            value: *const u16,
            reserved: u32,
            vtype: u32,
            data: *const u8,
            data_size: u32,
        ) -> i32;
        fn RegCloseKey(hkey: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            verb: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> *mut c_void;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn hkcu() -> *mut c_void {
        (0x80000001u32 as i32) as isize as *mut c_void
    }

    /// DSA Next's single install directory, taken from the JSON state
    /// (`InstallDir`, falling back to `dsa_state::home_dir()`). No Appx lookup,
    /// no ProgramData. In `--test` mode (`DSA_NEXT_TEST=1`) the real settings
    /// UI is active against the temporary directory instead of the installer
    /// placeholder flow.
    pub fn wsa_install_root() -> Option<PathBuf> {
        let root = super::dsa_state::get("InstallDir")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(super::dsa_state::home_dir);
        let test_mode = std::env::var("DSA_NEXT_TEST")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false);
        let required = [
            "dsa.exe",
            "dsa-hostd.exe",
            "dsa-app-window.exe",
            "dsa-wm.exe",
            "dsa-gfx.exe",
            "dsa-tray.exe",
            "dsa-kernel.exe",
            "dsa-process.exe",
            "dsa-notice.exe",
            "dsa-app.exe",
            "dsa-portable.exe",
            "dsa-next-window.exe",
            "dsa-hostd.json",
            "installed-package.json",
            "assets/7z.exe",
            "assets/7z.dll",
            "settings/DsaSettings.exe",
        ];
        let has_host = required.iter().all(|rel| {
            let p = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
            p.is_file()
        });
        if root.is_dir() && (test_mode || has_host) {
            Some(root)
        } else {
            None
        }
    }

    /// Same single-directory root; kept for the file-sync callers.
    pub fn refresh_wsa_install_root() -> Option<PathBuf> {
        wsa_install_root()
    }

    /// DSA's own CLI (`dsa.exe`) in the single DSA Next install directory,
    /// used to launch Android apps/intents. No WindowsApps alias or Appx.
    pub fn wsa_client_exe() -> Option<PathBuf> {
        let root = wsa_install_root().unwrap_or_else(super::dsa_state::home_dir);
        let exe = root.join("dsa.exe");
        exe.is_file().then_some(exe)
    }

    /// Open the Android Files app through DSA's CLI
    /// (`dsa.exe launch com.android.documentsui`).
    pub fn open_files() {
        if let Some(exe) = wsa_client_exe() {
            let exe_w = wide(&exe.to_string_lossy());
            let params = wide("launch com.android.documentsui");
            let dir_w = exe
                .parent()
                .map(|p| wide(&p.to_string_lossy()))
                .unwrap_or_else(|| wide(""));
            unsafe {
                ShellExecuteW(
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    exe_w.as_ptr(),
                    params.as_ptr(),
                    if dir_w.len() > 1 {
                        dir_w.as_ptr()
                    } else {
                        std::ptr::null()
                    },
                    SW_SHOWNORMAL,
                );
            }
        }
    }

    /// Open an external URL in the user's default browser.
    pub fn open_url(url: &str) {
        let op = wide("open");
        let file = wide(url);
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    /// Toggle Subsystem Screen Reader. WSA stores this as the DWORD value
    /// `ScreenReaderEnabled` under `HKCU\Software\Microsoft\WSA`.
    pub fn set_screen_reader(enabled: bool) {
        let val: u32 = if enabled { 1 } else { 0 };
        if let Some(key) = open_reg_wsa(true) {
            let sub = wide("ScreenReaderEnabled");
            unsafe {
                RegSetValueExW(
                    key,
                    sub.as_ptr(),
                    0,
                    REG_DWORD,
                    &val as *const u32 as *const u8,
                    std::mem::size_of::<u32>() as u32,
                );
                RegCloseKey(key);
            }
        }
    }

    /// Current ScreenReaderEnabled state (defaults to off when unset).
    pub fn screen_reader_enabled() -> bool {
        read_reg_wsa("ScreenReaderEnabled") == Some(1)
    }

    fn open_reg_wsa(create: bool) -> Option<*mut c_void> {
        let sub = wide("Software\\Microsoft\\WSA");
        unsafe {
            let mut key: *mut c_void = std::ptr::null_mut();
            if create {
                let mut disp = 0u32;
                if RegCreateKeyExW(
                    hkcu(),
                    sub.as_ptr(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    KEY_SET_VALUE | KEY_QUERY_VALUE,
                    std::ptr::null(),
                    &mut key,
                    &mut disp,
                ) != 0
                {
                    return None;
                }
            } else if RegOpenKeyExW(hkcu(), sub.as_ptr(), 0, KEY_READ, &mut key) != 0 {
                return None;
            }
            Some(key)
        }
    }

    fn read_reg_wsa(name: &str) -> Option<u32> {
        let key = open_reg_wsa(false)?;
        let nm = wide(name);
        unsafe {
            let mut ty = 0u32;
            let mut data: [u8; 4] = [0; 4];
            let mut cb = data.len() as u32;
            let r = RegQueryValueExW(
                key,
                nm.as_ptr(),
                std::ptr::null_mut(),
                &mut ty,
                data.as_mut_ptr(),
                &mut cb,
            );
            RegCloseKey(key);
            if r == 0 && ty == REG_DWORD && cb >= 4 {
                Some(u32::from_le_bytes(data))
            } else {
                None
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// DSA Settings backend (inlined). The original Windows Settings app
// (src\host\platform\windows\settings\DsaSettings) is a thin front end over
// `dsa.exe <command> --json`. This module keeps that contract and its startup
// arguments (--page, --app, --stack-with, --uninstall-app, --install-apk,
// --lang) while rendering inside DSA Next's own Hive UI.
// ─────────────────────────────────────────────────────────────────────────────
mod dsa_ui {
    use super::*;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::mpsc::{self, Receiver, TryRecvError};

    #[cfg(target_os = "windows")]
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    #[cfg(target_os = "windows")]
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            op: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> *mut std::ffi::c_void;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// dsa.exe: DSA_CLI, the exe folder and its parent (the settings folder
    /// layout), the JSON InstallDir, the default DSA Next folder, then PATH.
    pub fn locate_cli() -> Option<String> {
        if let Ok(v) = std::env::var("DSA_CLI") {
            if !v.trim().is_empty() {
                return Some(v);
            }
        }
        let mut cands: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                cands.push(dir.join("dsa.exe"));
                if let Some(parent) = dir.parent() {
                    cands.push(parent.join("dsa.exe"));
                }
            }
        }
        if let Some(inst) = dsa_state::get("InstallDir") {
            let p = PathBuf::from(inst.trim());
            cands.push(p.join("dsa.exe"));
            cands.push(p.join("settings").join("dsa.exe"));
        }
        cands.push(PathBuf::from(r"C:\Program Files\DSA Next\dsa.exe"));
        if let Some(install) = wsa_settings::wsa_install_root() {
            cands.push(install.join("dsa.exe"));
            cands.push(install.join("settings").join("dsa.exe"));
        }
        for c in cands {
            if c.is_file() {
                return Some(c.to_string_lossy().into_owned());
            }
        }
        let on_path = std::env::var_os("PATH")
            .map(|paths| {
                std::env::split_paths(&paths)
                    .any(|d| d.join("dsa.exe").is_file())
            })
            .unwrap_or(false);
        if on_path {
            Some("dsa.exe".to_string())
        } else {
            None
        }
    }

    fn run_owned(cli: &str, args: &[String]) -> Result<String, String> {
        let mut cmd = Command::new(cli);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("dsa command could not be started: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if out.status.success() {
            Ok(stdout)
        } else {
            let detail = stderr.strip_prefix("dsa: ").unwrap_or(&stderr).trim();
            Err(if detail.is_empty() {
                format!("dsa ended with code {}", out.status.code().unwrap_or(-1))
            } else {
                detail.to_string()
            })
        }
    }

    /// Runs `dsa <args>` hidden and returns stdout, or the service's refusal.
    pub fn run(args: &[&str]) -> Result<String, String> {
        let cli = locate_cli().unwrap_or_else(|| "dsa.exe".to_string());
        let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        run_owned(&cli, &owned)
    }

    pub fn json(args: &[&str]) -> Result<Value, String> {
        let out = run(args)?;
        serde_json::from_str(&out).map_err(|e| format!("dsa returned unreadable JSON: {e}"))
    }

    fn is_pkg(s: &str) -> bool {
        if s.is_empty() || s.len() > 255 {
            return false;
        }
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() < 2 {
            return false;
        }
        parts.iter().all(|part| {
            let mut chars = part.chars();
            matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    }

    #[derive(Default, Clone)]
    pub struct StartArgs {
        pub page: Option<String>,
        pub app: Option<String>,
        pub stack_with: Option<i64>,
        pub uninstall_app: Option<String>,
        pub install_apk: Option<String>,
        pub lang: Option<String>,
    }

    pub fn parse_start_args() -> StartArgs {
        let args: Vec<String> = std::env::args().collect();
        let val = |name: &str| {
            args.iter()
                .position(|a| a == name)
                .and_then(|i| args.get(i + 1))
                .cloned()
        };
        StartArgs {
            page: val("--page"),
            app: val("--app").filter(|p| is_pkg(p)),
            stack_with: val("--stack-with")
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|n| *n > 0),
            uninstall_app: val("--uninstall-app").filter(|p| is_pkg(p)),
            install_apk: val("--install-apk"),
            lang: val("--lang"),
        }
    }

    impl StartArgs {
        pub fn any(&self) -> bool {
            self.page.is_some()
                || self.app.is_some()
                || self.stack_with.is_some()
                || self.uninstall_app.is_some()
                || self.install_apk.is_some()
        }
    }

    pub fn has_start_args() -> bool {
        parse_start_args().any()
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum DsaPage {
        General,
        Memory,
        Apps,
        Background,
        Widgets,
        Games,
        Display,
        Device,
        Network,
        Updates,
        Advanced,
        Logs,
        About,
    }

    impl DsaPage {
        pub const ALL: [DsaPage; 13] = [
            DsaPage::General,
            DsaPage::Memory,
            DsaPage::Apps,
            DsaPage::Background,
            DsaPage::Widgets,
            DsaPage::Games,
            DsaPage::Display,
            DsaPage::Device,
            DsaPage::Network,
            DsaPage::Updates,
            DsaPage::Advanced,
            DsaPage::Logs,
            DsaPage::About,
        ];
        /// Pages shown in the DSA Next tab navigation card.
        pub const DSA_NEXT: [DsaPage; 2] = [DsaPage::General, DsaPage::Device];
        /// Pages shown in the Advanced Settings navigation card. Apps lives
        /// in the Apps tab, Updates in the title-bar Update button and About
        /// in the About tab.
        pub const NAV: [DsaPage; 8] = [
            DsaPage::Memory,
            DsaPage::Background,
            DsaPage::Widgets,
            DsaPage::Games,
            DsaPage::Display,
            DsaPage::Network,
            DsaPage::Logs,
            DsaPage::Advanced,
        ];
        pub fn in_nav(self) -> bool {
            Self::NAV.contains(&self)
        }
        pub fn in_dsa_next_nav(self) -> bool {
            Self::DSA_NEXT.contains(&self)
        }
        pub fn key(self) -> &'static str {
            match self {
                DsaPage::General => "general",
                DsaPage::Memory => "memory",
                DsaPage::Apps => "apps",
                DsaPage::Background => "background",
                DsaPage::Widgets => "widgets",
                DsaPage::Games => "games",
                DsaPage::Display => "display",
                DsaPage::Device => "device",
                DsaPage::Network => "network",
                DsaPage::Updates => "updates",
                DsaPage::Advanced => "advanced",
                DsaPage::Logs => "logs",
                DsaPage::About => "about",
            }
        }
        pub fn label(self) -> &'static str {
            match self {
                DsaPage::General => "General",
                DsaPage::Memory => "Memory",
                DsaPage::Apps => "Apps",
                DsaPage::Background => "Background",
                DsaPage::Widgets => "Widgets",
                DsaPage::Games => "Games",
                DsaPage::Display => "Display & GPU",
                DsaPage::Device => "Device identity",
                DsaPage::Network => "Network",
                DsaPage::Updates => "Updates",
                DsaPage::Advanced => "Advanced",
                DsaPage::Logs => "Logs",
                DsaPage::About => "About",
            }
        }
        pub fn from_key(s: &str) -> Option<DsaPage> {
            match s.to_ascii_lowercase().as_str() {
                "general" => Some(DsaPage::General),
                "memory" => Some(DsaPage::Memory),
                "apps" => Some(DsaPage::Apps),
                "background" => Some(DsaPage::Background),
                "widgets" => Some(DsaPage::Widgets),
                "games" => Some(DsaPage::Games),
                "display" => Some(DsaPage::Display),
                "device" | "identity" => Some(DsaPage::Device),
                "network" => Some(DsaPage::Network),
                "updates" | "android" => Some(DsaPage::Updates),
                "advanced" => Some(DsaPage::Advanced),
                "logs" => Some(DsaPage::Logs),
                "about" => Some(DsaPage::About),
                _ => None,
            }
        }
    }

    fn jstr<'a>(v: &'a Value, k: &str) -> &'a str {
        v.get(k).and_then(|x| x.as_str()).unwrap_or("")
    }
    fn jbool(v: &Value, k: &str) -> bool {
        v.get(k).and_then(|x| x.as_bool()).unwrap_or(false)
    }
    fn jbool_or(v: &Value, k: &str, missing: bool) -> bool {
        v.get(k).and_then(|x| x.as_bool()).unwrap_or(missing)
    }
    fn jarr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
        v.get(k)
            .and_then(|x| x.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[])
    }
    fn jint(v: &Value, k: &str) -> i64 {
        v.get(k)
            .and_then(|x| {
                x.as_i64()
                    .or_else(|| x.as_u64().map(|n| n as i64))
                    .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
            })
            .unwrap_or(0)
    }


    fn fmt_bytes(n: u64) -> String {
        if n >= 1_073_741_824 {
            format!("{:.1} GB", n as f64 / 1_073_741_824.0)
        } else if n >= 1_048_576 {
            format!("{:.1} MB", n as f64 / 1_048_576.0)
        } else if n >= 1024 {
            format!("{:.0} KB", n as f64 / 1024.0)
        } else {
            format!("{n} B")
        }
    }
    fn fmt_kb(kb: u64) -> String {
        if kb >= 1_048_576 {
            format!("{:.2} GB", kb as f64 / 1_048_576.0)
        } else {
            format!("{:.0} MB", kb as f64 / 1024.0)
        }
    }

    type PageMap = serde_json::Map<String, Value>;
    type LoadResult = (DsaPage, PageMap);

    enum FlowMsg {
        Uninstalled(Value, Result<Value, String>),
        ApkInfo(Result<Value, String>),
        ApkInstalled(Result<Value, String>),
    }

    fn load_page(page: DsaPage, lang: &str) -> PageMap {
        let mut map = PageMap::new();
        macro_rules! put {
            ($key:expr, $args:expr) => {
                match json($args) {
                    Ok(v) => {
                        map.insert($key.to_string(), v);
                    }
                    Err(e) => {
                        map.insert(format!("{}_error", $key), Value::String(e));
                    }
                }
            };
        }
        put!("status", &["status", "--json"]);
        put!("settings", &["settings", "--json"]);
        match page {
            DsaPage::General => {
                let fixes: Vec<String> = map
                    .get("status")
                    .map(|st| {
                        jarr(st, "virtualization_fixes")
                            .iter()
                            .filter_map(|s| s.as_str().map(|x| x.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                if !fixes.is_empty() {
                    let mut args: Vec<String> = vec!["virtualization".into(), "plan".into()];
                    args.extend(fixes);
                    args.push("--lang".into());
                    args.push(lang.to_string());
                    args.push("--json".into());
                    if let Some(cli) = locate_cli() {
                        match run_owned(&cli, &args) {
                            Ok(out) => {
                                map.insert(
                                    "virt_plan".into(),
                                    serde_json::from_str(&out).unwrap_or(Value::Null),
                                );
                            }
                            Err(e) => {
                                map.insert("virt_plan_error".into(), Value::String(e));
                            }
                        }
                    }
                }
            }
            DsaPage::Memory => put!("memory", &["memory", "--json"]),
            DsaPage::Apps => {
                put!("apps_list", &["apps", "list", "--if-running", "--json"]);
                put!("app_window", &["app-window", "--json"]);
            }
            DsaPage::Background => put!("background", &["background", "list", "--json"]),
            DsaPage::Widgets => {
                put!("widgets", &["widgets", "list", "--by-app", "--if-running", "--json"])
            }
            DsaPage::Games => {
                put!("games", &["games", "list", "--json"]);
                put!("gamepads", &["gamepads", "list", "--json"]);
                put!("keymap_look", &["keymap", "look", "--json"]);
                put!("keymaps", &["keymap", "list", "--json"]);
                put!("games_addable", &["games", "addable", "--json"]);
            }
            DsaPage::Display => put!("gpus", &["gpus", "--json"]),
            DsaPage::Device => put!("device", &["settings", "device", "--json"]),
            DsaPage::Updates => {
                put!("android_version", &["android", "version", "--json"]);
                put!("update", &["update", "--json"]);
            }
            DsaPage::Advanced => {
                put!("backup", &["backup", "status", "--json"]);
                put!("arm", &["arm-translation", "status", "--json"]);
                put!("gapps", &["gapps", "status", "--json"]);
                put!("stores", &["stores", "status", "--json"]);
                put!("widevine", &["drm", "widevine", "status", "--json"]);
                put!("winfsp", &["files", "winfsp", "--json"]);
            }
            DsaPage::Network | DsaPage::Logs | DsaPage::About => {}
        }
        map
    }

    pub struct DsaUiState {
        pub page: DsaPage,
        pub focus_app: Option<String>,
        pub stack_with: Option<i64>,
        pub uninstall_app: Option<String>,
        pub install_apk: Option<String>,
        lang: Option<String>,
        status: Value,
        settings: Value,
        data: PageMap,
        loaded_page: Option<DsaPage>,
        last_load: Instant,
        loading: bool,
        rx: Option<Receiver<LoadResult>>,
        action_rx: Option<Receiver<(String, Result<String, String>)>>,
        action_label: Option<String>,
        message: Option<(String, Instant)>,
        error: Option<(String, Instant)>,
        search: String,
        expanded_app: Option<String>,
        buf: HashMap<String, String>,
        confirm_uninstall: Option<String>,
        reset_confirm: bool,
        downgrade_confirm: Option<String>,
        flow_rx: Option<Receiver<FlowMsg>>,
        uninstall_started: bool,
        uninstall_info: Value,
        uninstall_result: Option<Result<Value, String>>,
        uninstall_close_at: Option<Instant>,
        apk_info_started: bool,
        apk_info: Option<Result<Value, String>>,
        apk_install_started: bool,
        apk_install_result: Option<Result<Value, String>>,
        log_rx: Option<Receiver<String>>,
        log_pid_rx: Option<Receiver<u32>>,
        log_pid: Option<u32>,
        log_lines: Vec<String>,
        log_priority: usize,
        log_paused: bool,
        log_retry_at: Option<Instant>,
        log_ready: bool,
        has_cli: bool,
        wants: bool,
        flow_kind: u8,
    }

    impl DsaUiState {
        pub fn new() -> Self {
            let start = parse_start_args();
            let mut page = start
                .page
                .as_deref()
                .and_then(DsaPage::from_key)
                .or_else(|| {
                    (start.app.is_some()
                        || start.uninstall_app.is_some()
                        || start.install_apk.is_some())
                    .then_some(DsaPage::Apps)
                })
                .or_else(|| start.stack_with.map(|_| DsaPage::Widgets))
                .unwrap_or(DsaPage::General);
            if page == DsaPage::Updates {
                page = DsaPage::General;
            }
            let has_cli = locate_cli().is_some();
            // DsaSettings is the dedicated settings UI: always show the real
            // settings surface, even when dsa.exe is missing (the page then
            // reports that clearly instead of falling back to another UI).
            let wants = true;
            Self {
                page,
                focus_app: start.app,
                stack_with: start.stack_with,
                uninstall_app: start.uninstall_app,
                install_apk: start.install_apk,
                lang: start.lang,
                status: Value::Null,
                settings: Value::Null,
                data: PageMap::new(),
                loaded_page: None,
                last_load: Instant::now() - Duration::from_secs(60),
                loading: false,
                rx: None,
                action_rx: None,
                action_label: None,
                message: None,
                error: None,
                search: String::new(),
                expanded_app: None,
                buf: HashMap::new(),
                confirm_uninstall: None,
                reset_confirm: false,
                downgrade_confirm: None,
                flow_rx: None,
                uninstall_started: false,
                uninstall_info: Value::Null,
                uninstall_result: None,
                uninstall_close_at: None,
                apk_info_started: false,
                apk_info: None,
                apk_install_started: false,
                apk_install_result: None,
                log_rx: None,
                log_pid_rx: None,
                log_pid: None,
                log_lines: Vec::new(),
                log_priority: 2,
                log_paused: false,
                log_retry_at: None,
                log_ready: false,
                has_cli,
                wants,
                flow_kind: 0,
            }
        }

        pub fn should_show(&self) -> bool {
            self.uninstall_app.is_some() || self.install_apk.is_some() || self.wants_start_page()
        }

        pub fn wants_start_page(&self) -> bool {
            self.wants
        }

        fn lang_tag(&self) -> String {
            self.lang
                .clone()
                .or_else(|| std::env::var("DSA_LANG").ok().filter(|s| !s.is_empty()))
                .unwrap_or_else(|| "en".to_string())
        }



        fn refresh(&mut self, ctx: &egui::Context) {
            if self.loading {
                return;
            }
            if locate_cli().is_none() {
                self.has_cli = false;
                self.error = Some((
                    "dsa.exe was not found (DSA_CLI, install folder or PATH)".into(),
                    Instant::now(),
                ));
                return;
            }
            self.has_cli = true;
            self.wants = true;
            let page = self.page;
            let lang = self.lang_tag();
            let (tx, rx) = mpsc::channel();
            self.rx = Some(rx);
            self.loading = true;
            ctx.request_repaint_after(Duration::from_millis(200));
            std::thread::spawn(move || {
                let map = load_page(page, &lang);
                let _ = tx.send((page, map));
            });
        }

        fn act(&mut self, label: &str, args: Vec<String>, ctx: &egui::Context) {
            if self.action_rx.is_some() {
                self.error = Some(("Please wait for the current action to finish".into(), Instant::now()));
                return;
            }
            let cli = locate_cli();
            let label_owned = label.to_string();
            let (tx, rx) = mpsc::channel();
            self.action_rx = Some(rx);
            self.action_label = Some(label_owned.clone());
            self.error = None;
            ctx.request_repaint_after(Duration::from_millis(200));
            std::thread::spawn(move || {
                let res = match cli {
                    Some(cli) => run_owned(&cli, &args),
                    None => Err("dsa.exe was not found (DSA_CLI, install folder or PATH)".into()),
                };
                let _ = tx.send((label_owned, res));
            });
        }

        fn act_refs(&mut self, label: &str, args: &[&str], ctx: &egui::Context) {
            self.act(label, args.iter().map(|s| s.to_string()).collect(), ctx);
        }

        fn set_bool(&mut self, name: &str, on: bool, ctx: &egui::Context) {
            self.act_refs(
                &format!("Set {name} {}", if on { "on" } else { "off" }),
                &["settings", "set", name, if on { "on" } else { "off" }],
                ctx,
            );
        }

        fn set_val(&mut self, name: &str, value: &str, ctx: &egui::Context) {
            self.act_refs(
                &format!("Set {name} = {value}"),
                &["settings", "set", name, value],
                ctx,
            );
        }

        fn start_log_stream(&mut self) {
            if self.log_rx.is_some() {
                return;
            }
            let Some(cli) = locate_cli() else { return };
            let prio = match self.log_priority {
                0 => "V",
                1 => "D",
                2 => "I",
                3 => "W",
                4 => "E",
                _ => "F",
            };
            let (tx, rx) = mpsc::channel::<String>();
            let (pid_tx, pid_rx) = mpsc::channel::<u32>();
            self.log_rx = Some(rx);
            self.log_pid_rx = Some(pid_rx);
            self.log_ready = true;
            self.log_retry_at = None;
            let prio = prio.to_string();
            std::thread::spawn(move || {
                let mut cmd = Command::new(&cli);
                cmd.args(["logcat", "--json", &format!("*:{prio}")])
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                if let Ok(mut child) = cmd.spawn() {
                    let _ = pid_tx.send(child.id());
                    if let Some(stdout) = child.stdout.take() {
                        let reader = BufReader::new(stdout);
                        for line in reader.lines().map_while(Result::ok) {
                            if tx.send(line).is_err() {
                                let _ = child.kill();
                                break;
                            }
                        }
                    }
                    let _ = child.wait();
                }
            });
        }

        fn stop_log_stream(&mut self) {
            self.log_rx = None;
            self.log_pid_rx = None;
            if let Some(pid) = self.log_pid.take() {
                kill_pid(pid);
            }
        }

        fn poll(&mut self, ctx: &egui::Context) {
            let mut load_done: Option<Result<LoadResult, String>> = None;
            if let Some(rx) = &self.rx {
                match rx.try_recv() {
                    Ok(v) => load_done = Some(Ok(v)),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        load_done = Some(Err("The dsa command ended without a reply".into()))
                    }
                }
            }
            if let Some(res) = load_done {
                self.rx = None;
                self.loading = false;
                match res {
                    Ok((page, map)) => {
                        self.last_load = Instant::now();
                        self.loaded_page = Some(page);
                        if let Some(st) = map.get("status") {
                            self.status = st.clone();
                        }
                        if let Some(se) = map.get("settings") {
                            self.settings = se.clone();
                        }
                        let errs: Vec<String> = ["status_error", "settings_error"]
                            .iter()
                            .filter_map(|k| map.get(*k).and_then(|v| v.as_str()).map(|s| s.to_string()))
                            .collect();
                        if !errs.is_empty() {
                            self.error = Some((errs.join(" / "), Instant::now()));
                        }
                        self.data = map;
                    }
                    Err(e) => {
                        self.last_load = Instant::now();
                        self.error = Some((e, Instant::now()));
                    }
                }
            }

            let mut action_done: Option<(String, Result<String, String>)> = None;
            if let Some(rx) = &self.action_rx {
                match rx.try_recv() {
                    Ok((label, res)) => action_done = Some((label, res)),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        action_done = Some((
                            "action".into(),
                            Err("The dsa command ended without a reply".into()),
                        ))
                    }
                }
            }
            if let Some((label, res)) = action_done {
                self.action_rx = None;
                self.action_label = None;
                match res {
                    Ok(out) => {
                        let msg = if out.is_empty() {
                            label.clone()
                        } else if label == "Show recovery key" {
                            match serde_json::from_str::<Value>(&out) {
                                Ok(v) => {
                                    let k = jstr(&v, "recovery_key").to_string();
                                    if !k.is_empty() {
                                        self.buf.insert("recovery_key_shown".into(), k);
                                    }
                                    "Recovery key shown below".to_string()
                                }
                                Err(_) => out,
                            }
                        } else if label == "Update DSA now" {
                            match serde_json::from_str::<Value>(&out) {
                                Ok(v) => {
                                    let inst = jstr(&v, "installing").to_string();
                                    let detail = jstr(&v, "detail").to_string();
                                    if !detail.is_empty() {
                                        detail
                                    } else if !inst.is_empty() {
                                        format!("Installing DSA {inst}")
                                    } else {
                                        "DSA is up to date".to_string()
                                    }
                                }
                                Err(_) => out,
                            }
                        } else if out.starts_with('{') || out.starts_with('[') {
                            label.clone()
                        } else {
                            format!("{label}: {out}")
                        };
                        self.message = Some((msg, Instant::now()));
                        self.error = None;
                    }
                    Err(e) => {
                        self.error = Some((e, Instant::now()));
                    }
                }
                self.loaded_page = None;
            }

            let mut flow_done: Option<FlowMsg> = None;
            let mut flow_gone = false;
            if let Some(rx) = &self.flow_rx {
                match rx.try_recv() {
                    Ok(msg) => flow_done = Some(msg),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => flow_gone = true,
                }
            }
            if flow_gone {
                self.flow_rx = None;
                let err = "The dsa command ended without a reply".to_string();
                match self.flow_kind {
                    1 if self.uninstall_result.is_none() => {
                        self.uninstall_result = Some(Err(err));
                    }
                    2 if self.apk_info.is_none() => {
                        self.apk_info = Some(Err(err));
                    }
                    3 if self.apk_install_result.is_none() => {
                        self.apk_install_result = Some(Err(err));
                    }
                    _ => {}
                }
                self.flow_kind = 0;
            }
            if let Some(msg) = flow_done {
                self.flow_rx = None;
                self.flow_kind = 0;
                match msg {
                    FlowMsg::Uninstalled(info, res) => {
                        self.uninstall_info = info;
                        if let Ok(v) = &res {
                            if jbool(v, "uninstalled") {
                                self.uninstall_close_at =
                                    Some(Instant::now() + Duration::from_millis(2200));
                            }
                        }
                        self.uninstall_result = Some(res);
                    }
                    FlowMsg::ApkInfo(res) => {
                        self.apk_info = Some(res);
                    }
                    FlowMsg::ApkInstalled(res) => {
                        self.apk_install_result = Some(res);
                    }
                }
            }

            let mut got_pid: Option<u32> = None;
            let mut pid_gone = false;
            if let Some(rx) = &self.log_pid_rx {
                match rx.try_recv() {
                    Ok(pid) => got_pid = Some(pid),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => pid_gone = true,
                }
            }
            if let Some(pid) = got_pid {
                self.log_pid = Some(pid);
                self.log_pid_rx = None;
            }
            if pid_gone {
                self.log_pid_rx = None;
            }

            let mut log_done = false;
            let mut got = Vec::new();
            if let Some(rx) = &self.log_rx {
                loop {
                    match rx.try_recv() {
                        Ok(line) => got.push(line),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            log_done = true;
                            break;
                        }
                    }
                }
            }
            if !got.is_empty() {
                if self.log_lines.len() > 4800 {
                    let drop = self.log_lines.len() - 4000;
                    self.log_lines.drain(0..drop);
                }
                for line in got {
                    self.log_lines.push(format_log_line(&line));
                }
                ctx.request_repaint();
            }
            if log_done {
                self.log_rx = None;
                self.log_pid = None;
                self.log_retry_at = Some(Instant::now() + Duration::from_secs(3));
            }

            // Auto-refresh stable pages; a changed page loads at once.
            let interval = match self.page {
                DsaPage::General | DsaPage::Memory => Duration::from_secs(3),
                DsaPage::Background | DsaPage::Widgets | DsaPage::Games => Duration::from_secs(8),
                DsaPage::Logs => Duration::from_secs(20),
                _ => Duration::from_secs(15),
            };
            if !self.loading
                && self.action_rx.is_none()
                && self.flow_rx.is_none()
                && (self.loaded_page != Some(self.page) || self.last_load.elapsed() >= interval)
            {
                self.refresh(ctx);
            }
            if self.page == DsaPage::Logs
                && self.log_rx.is_none()
                && !self.log_paused
                && self.log_retry_at.is_none_or(|t| Instant::now() >= t)
            {
                self.start_log_stream();
            }
            if let Some(t) = self.uninstall_close_at {
                if Instant::now() >= t {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 12))
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                ))
                .corner_radius(8)
                .inner_margin(egui::Margin::same(10))
                .show(ui, add)
                .inner
        }

        fn heading(ui: &mut egui::Ui, text: &str) {
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(text)
                    .size(12.0)
                    .strong()
                    .color(Color32::from_rgb(255, 185, 95)),
            );
        }

        fn kv(ui: &mut egui::Ui, k: &str, v: &str) {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(k)
                        .size(11.0)
                        .color(Color32::from_rgb(180, 174, 165)),
                );
                ui.label(egui::RichText::new(v).size(11.0));
            });
        }

        fn toggle(ui: &mut egui::Ui, label: &str, on: bool) -> bool {
            let mut v = on;
            ui.checkbox(&mut v, egui::RichText::new(label).size(11.0));
            v != on
        }

        fn apply_style(ui: &mut egui::Ui) {
            let v = ui.visuals_mut();
            v.dark_mode = true;
            v.override_text_color = Some(Color32::from_rgb(240, 238, 235));
            v.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
            v.widgets.inactive.weak_bg_fill =
                Color32::from_rgba_unmultiplied(255, 255, 255, 12);
            v.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 34);
            v.widgets.hovered.weak_bg_fill =
                Color32::from_rgba_unmultiplied(255, 255, 255, 24);
            v.widgets.active.bg_fill = Color32::from_rgba_unmultiplied(255, 185, 95, 110);
            v.widgets.active.weak_bg_fill =
                Color32::from_rgba_unmultiplied(255, 185, 95, 74);
            v.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
            v.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
            v.widgets.active.corner_radius = egui::CornerRadius::same(5);
            v.widgets.inactive.fg_stroke.color = Color32::from_rgb(236, 233, 229);
            v.widgets.hovered.fg_stroke.color = Color32::WHITE;
            v.widgets.active.fg_stroke.color = Color32::WHITE;
            v.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 185, 95, 90);
            v.selection.stroke.color = Color32::from_rgb(255, 209, 150);
            v.hyperlink_color = Color32::from_rgb(255, 185, 95);
            v.window_fill = Color32::from_rgba_unmultiplied(20, 19, 24, 245);
            v.extreme_bg_color = Color32::from_rgba_unmultiplied(8, 8, 10, 190);
            v.faint_bg_color = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
            ui.spacing_mut().button_padding = egui::vec2(9.0, 4.0);
            ui.spacing_mut().interact_size.y = 22.0;
            ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
        }

        fn error_text(&self) -> Option<String> {
            self.error.as_ref().and_then(|(e, t)| {
                (t.elapsed() < Duration::from_secs(45)).then(|| e.clone())
            })
        }

        fn ok_text(&self) -> Option<String> {
            self.message.as_ref().and_then(|(m, t)| {
                (t.elapsed() < Duration::from_secs(12)).then(|| m.clone())
            })
        }

        fn reset_page_state(&mut self, p: DsaPage) {
            if self.page == DsaPage::Logs {
                self.stop_log_stream();
            }
            self.page = p;
            self.loaded_page = None;
            self.search.clear();
            self.reset_confirm = false;
            self.downgrade_confirm = None;
            self.buf.clear();
            if p == DsaPage::Logs {
                self.log_retry_at = None;
            }
        }

        /// Switches page from outside the navigation pane (e.g. the Apps tab).
        pub fn select_page(&mut self, page: DsaPage) {
            if self.page != page {
                self.reset_page_state(page);
            }
        }

        /// One-line navigation glyph per settings page, drawn in the same
        /// 16 px icon column as the DSA Windows settings navigation pane.
        fn nav_icon(painter: &egui::Painter, page: DsaPage, c: Pos2, color: Color32) {
            let st = Stroke::new(1.25_f32, color);
            let rr = |dx: f32, dy: f32, w: f32, h: f32| {
                Rect::from_center_size(Pos2::new(c.x + dx, c.y + dy), Vec2::new(w, h))
            };
            match page {
                DsaPage::General => {
                    painter.circle_stroke(c, 5.2, st);
                    painter.circle_filled(c, 1.9, color);
                }
                DsaPage::Memory => {
                    let r = rr(0.0, 0.0, 10.0, 10.0);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(2),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    painter.rect_filled(rr(0.0, 0.0, 4.0, 4.0), egui::CornerRadius::same(1), color);
                    for d in [-3.2_f32, 0.0, 3.2] {
                        painter.line_segment(
                            [Pos2::new(c.x + d, c.y - 7.2), Pos2::new(c.x + d, c.y - 5.0)],
                            st,
                        );
                        painter.line_segment(
                            [Pos2::new(c.x + d, c.y + 5.0), Pos2::new(c.x + d, c.y + 7.2)],
                            st,
                        );
                        painter.line_segment(
                            [Pos2::new(c.x - 7.2, c.y + d), Pos2::new(c.x - 5.0, c.y + d)],
                            st,
                        );
                        painter.line_segment(
                            [Pos2::new(c.x + 5.0, c.y + d), Pos2::new(c.x + 7.2, c.y + d)],
                            st,
                        );
                    }
                }
                DsaPage::Apps => {
                    for dx in [-3.4_f32, 3.4] {
                        for dy in [-3.4_f32, 3.4] {
                            painter.rect_filled(
                                rr(dx, dy, 4.6, 4.6),
                                egui::CornerRadius::same(1),
                                color,
                            );
                        }
                    }
                }
                DsaPage::Background => {
                    let r = rr(0.0, 0.0, 14.0, 11.0);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(2),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    painter.circle_filled(Pos2::new(c.x - 3.2, c.y - 2.6), 1.4, color);
                    painter.add(egui::Shape::line(
                        vec![
                            Pos2::new(c.x - 5.6, c.y + 4.2),
                            Pos2::new(c.x - 1.2, c.y - 0.4),
                            Pos2::new(c.x + 1.8, c.y + 2.5),
                            Pos2::new(c.x + 3.8, c.y + 0.8),
                            Pos2::new(c.x + 5.8, c.y + 4.2),
                        ],
                        Stroke::new(1.1_f32, color),
                    ));
                }
                DsaPage::Widgets => {
                    for (dx, dy, w, h) in [
                        (-3.6_f32, -2.6_f32, 5.2_f32, 4.2_f32),
                        (3.6, -3.4, 5.2, 5.8),
                        (-3.6, 3.6, 5.2, 3.4),
                        (3.6, 3.6, 5.2, 3.4),
                    ] {
                        painter.rect_stroke(
                            rr(dx, dy, w, h),
                            egui::CornerRadius::same(1),
                            st,
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                DsaPage::Games => {
                    let r = rr(0.0, 0.5, 15.0, 10.0);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(5),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 4.7, c.y + 0.5), Pos2::new(c.x - 1.7, c.y + 0.5)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 3.2, c.y - 1.0), Pos2::new(c.x - 3.2, c.y + 2.0)],
                        st,
                    );
                    painter.circle_filled(Pos2::new(c.x + 3.0, c.y - 0.6), 1.0, color);
                    painter.circle_filled(Pos2::new(c.x + 5.0, c.y + 1.2), 1.0, color);
                }
                DsaPage::Display => {
                    let r = rr(0.0, -1.2, 14.0, 9.5);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(2),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 3.4, c.y + 5.0), Pos2::new(c.x - 4.8, c.y + 7.0)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x + 3.4, c.y + 5.0), Pos2::new(c.x + 4.8, c.y + 7.0)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 4.8, c.y + 7.0), Pos2::new(c.x + 4.8, c.y + 7.0)],
                        st,
                    );
                }
                DsaPage::Device => {
                    let r = rr(0.0, 0.0, 9.0, 14.5);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(2),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    painter.circle_filled(Pos2::new(c.x, c.y + 4.8), 0.9, color);
                }
                DsaPage::Network => {
                    painter.circle_stroke(c, 6.2, st);
                    painter.line_segment(
                        [Pos2::new(c.x - 6.2, c.y), Pos2::new(c.x + 6.2, c.y)],
                        st,
                    );
                    let pts: Vec<Pos2> = (0..=20)
                        .map(|i| {
                            let a = i as f32 / 20.0 * TAU;
                            Pos2::new(c.x + 2.9 * a.cos(), c.y + 6.2 * a.sin())
                        })
                        .collect();
                    painter.add(egui::Shape::line(pts, Stroke::new(1.0_f32, color)));
                }
                DsaPage::Updates => {
                    painter.line_segment(
                        [Pos2::new(c.x - 2.8, c.y - 5.0), Pos2::new(c.x - 2.8, c.y + 3.0)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 5.0, c.y + 0.8), Pos2::new(c.x - 2.8, c.y + 3.2)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x - 2.8, c.y + 3.2), Pos2::new(c.x - 0.6, c.y + 0.8)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x + 2.8, c.y + 5.0), Pos2::new(c.x + 2.8, c.y - 3.0)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x + 0.6, c.y - 0.8), Pos2::new(c.x + 2.8, c.y - 3.2)],
                        st,
                    );
                    painter.line_segment(
                        [Pos2::new(c.x + 2.8, c.y - 3.2), Pos2::new(c.x + 5.0, c.y - 0.8)],
                        st,
                    );
                }
                DsaPage::Advanced => {
                    for (y, knob) in [(-4.2_f32, -2.0_f32), (0.0_f32, 2.4_f32), (4.2_f32, -0.8_f32)] {
                        let yy = c.y + y;
                        painter.line_segment(
                            [Pos2::new(c.x - 6.0, yy), Pos2::new(c.x + 6.0, yy)],
                            st,
                        );
                        painter.circle_filled(Pos2::new(c.x + knob, yy), 1.8, color);
                    }
                }
                DsaPage::Logs => {
                    let r = rr(0.0, 0.0, 12.0, 14.0);
                    painter.rect_stroke(
                        r,
                        egui::CornerRadius::same(2),
                        st,
                        egui::StrokeKind::Inside,
                    );
                    for dy in [-3.4_f32, 0.0, 3.4] {
                        painter.line_segment(
                            [Pos2::new(c.x - 3.6, c.y + dy), Pos2::new(c.x + 3.6, c.y + dy)],
                            Stroke::new(1.05_f32, color),
                        );
                    }
                }
                DsaPage::About => {
                    painter.circle_stroke(c, 6.2, st);
                    painter.line_segment(
                        [Pos2::new(c.x, c.y - 0.8), Pos2::new(c.x, c.y + 3.5)],
                        Stroke::new(1.3_f32, color),
                    );
                    painter.circle_filled(Pos2::new(c.x, c.y - 3.5), 1.0, color);
                }
            }
        }

        /// Renders the DSA Windows-style settings surface inside `rect`.
        /// The Hive shell paints the glass cards behind this surface, so the
        /// navigation card and the page card stay visually separate over the
        /// user's wallpaper.
        pub fn paint_embedded(
            &mut self,
            ctx: &egui::Context,
            rect: Rect,
            tab: AppSection,
        ) {
            self.poll(ctx);
            let accent = Color32::from_rgb(255, 185, 95);
            let muted = Color32::from_rgb(180, 174, 165);
            egui::Area::new(egui::Id::new("dsa-settings-ui"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.set_clip_rect(rect);
                    ui.set_min_size(rect.size());
                    ui.set_max_size(rect.size());
                    let _ = ui.allocate_rect(rect, egui::Sense::click_and_drag());
                    Self::apply_style(ui);
                    if self.uninstall_app.is_some() {
                        ui.painter().rect_filled(
                            rect,
                            egui::CornerRadius::same(14),
                            Color32::from_rgba_unmultiplied(15, 14, 20, 244),
                        );
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(14.0, 12.0))),
                            |ui| self.paint_uninstall(ui, ctx, accent),
                        );
                        return;
                    }
                    if self.install_apk.is_some() {
                        ui.painter().rect_filled(
                            rect,
                            egui::CornerRadius::same(14),
                            Color32::from_rgba_unmultiplied(15, 14, 20, 244),
                        );
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(14.0, 12.0))),
                            |ui| self.paint_install_apk(ui, ctx, accent),
                        );
                        return;
                    }
                    let with_sidebar = matches!(
                        tab,
                        AppSection::DsaNext | AppSection::AdvancedSettings
                    );
                    let side_card = Rect::from_min_size(
                        rect.min,
                        Vec2::new(DSA_SIDEBAR_W, rect.height()),
                    );
                    let content_card = if with_sidebar {
                        Rect::from_min_max(
                            Pos2::new(
                                rect.left() + DSA_SIDEBAR_W + DSA_CARD_GAP,
                                rect.top(),
                            ),
                            rect.max,
                        )
                    } else {
                        rect
                    };
                    let right_rect = if with_sidebar {
                        let side = side_card.shrink2(egui::vec2(13.0, 11.0));
                        let p = ui.painter().clone();
                        let (nav_pages, nav_title): (&[DsaPage], &str) = match tab {
                            AppSection::DsaNext => (&DsaPage::DSA_NEXT, "DSA Next"),
                            _ => (&DsaPage::NAV, "Settings"),
                        };
                        // Navigation card: header + Fluent-style rows with a
                        // 3 px selection bar and hand-drawn page glyphs.
                        p.text(
                            Pos2::new(side.left() + 2.0, side.top() + 1.0),
                            Align2::LEFT_TOP,
                            nav_title,
                            font(13.5, Weight::SemiBold),
                            Color32::from_rgb(246, 244, 241),
                        );
                        p.text(
                            Pos2::new(side.right() - 1.0, side.top() + 5.0),
                            Align2::RIGHT_TOP,
                            format!("dsa · {}", self.lang_tag()),
                            font(9.5, Weight::Regular),
                            Color32::from_rgb(150, 145, 138),
                        );
                        let mut y = side.top() + 26.0;
                        for &page in nav_pages {
                            if page == DsaPage::Advanced
                                && tab == AppSection::AdvancedSettings
                            {
                                p.line_segment(
                                    [
                                        Pos2::new(side.left() + 4.0, y + 3.0),
                                        Pos2::new(side.right() - 4.0, y + 3.0),
                                    ],
                                    Stroke::new(
                                        1.0_f32,
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                                    ),
                                );
                                y += 9.0;
                            }
                            let row = Rect::from_min_size(
                                Pos2::new(side.left(), y),
                                Vec2::new(side.width(), 26.0),
                            );
                            let resp = ui.interact(
                                row,
                                ui.id().with(("dsa-nav", page.key())),
                                Sense::click(),
                            );
                            let active = page == self.page;
                            if active {
                                p.rect_filled(
                                    row,
                                    egui::CornerRadius::same(7),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                                );
                                p.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(row.left() + 1.0, row.center().y - 7.5),
                                        Vec2::new(3.0, 15.0),
                                    ),
                                    egui::CornerRadius::same(2),
                                    accent,
                                );
                            } else if resp.hovered() {
                                p.rect_filled(
                                    row,
                                    egui::CornerRadius::same(7),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                                );
                            }
                            let icon_col = if active {
                                accent
                            } else if resp.hovered() {
                                Color32::from_rgb(225, 221, 214)
                            } else {
                                Color32::from_rgb(165, 160, 152)
                            };
                            Self::nav_icon(
                                &p,
                                page,
                                Pos2::new(row.left() + 21.0, row.center().y),
                                icon_col,
                            );
                            p.text(
                                Pos2::new(row.left() + 38.0, row.center().y),
                                Align2::LEFT_CENTER,
                                page.label(),
                                font(
                                    11.0,
                                    if active {
                                        Weight::SemiBold
                                    } else {
                                        Weight::Medium
                                    },
                                ),
                                if active {
                                    Color32::WHITE
                                } else if resp.hovered() {
                                    Color32::from_rgb(246, 244, 241)
                                } else {
                                    Color32::from_rgb(220, 215, 207)
                                },
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() && self.page != page {
                                self.reset_page_state(page);
                            }
                            y += 26.0;
                        }
                        content_card.shrink2(egui::vec2(14.0, 11.0))
                    } else {
                        content_card.shrink2(egui::vec2(14.0, 11.0))
                    };
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(right_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                            ui.set_clip_rect(right_rect);
                            ui.set_width(right_rect.width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(self.page.label())
                                        .size(15.0)
                                        .strong()
                                        .color(Color32::from_rgb(246, 244, 241)),
                                );
                                if self.loading
                                    || self.action_rx.is_some()
                                    || self.flow_rx.is_some()
                                {
                                    ui.spinner();
                                }
                                if let Some(label) = &self.action_label {
                                    ui.label(
                                        egui::RichText::new(label).size(10.0).color(muted),
                                    );
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.button("Refresh").clicked() {
                                            self.loaded_page = None;
                                            self.refresh(ctx);
                                        }
                                        if !self.has_cli {
                                            ui.colored_label(
                                                Color32::from_rgb(255, 180, 120),
                                                "dsa.exe not found",
                                            );
                                        }
                                    },
                                );
                            });
                            ui.add_space(1.0);
                            if let Some(err) = self.error_text() {
                                ui.colored_label(
                                    Color32::from_rgb(255, 165, 155),
                                    format!("⚠ {err}"),
                                );
                            }
                            if let Some(msg) = self.ok_text() {
                                ui.colored_label(
                                    Color32::from_rgb(150, 230, 160),
                                    format!("✓ {msg}"),
                                );
                            }
                            let used = ui.cursor().top() - right_rect.top();
                            let body_h = (right_rect.height() - used - 2.0).max(90.0);
                            egui::ScrollArea::vertical()
                                .id_salt(("dsa-page-scroll", self.page.key()))
                                .auto_shrink([false, false])
                                .max_height(body_h)
                                .show(ui, |ui| {
                                    ui.set_width(right_rect.width() - 8.0);
                                    match self.page {
                                        DsaPage::General => self.paint_general(ui, ctx),
                                        DsaPage::Memory => self.paint_memory(ui, ctx),
                                        DsaPage::Apps => self.paint_apps(ui, ctx),
                                        DsaPage::Background => self.paint_background(ui, ctx),
                                        DsaPage::Widgets => self.paint_widgets(ui, ctx),
                                        DsaPage::Games => self.paint_games(ui, ctx),
                                        DsaPage::Display => self.paint_display(ui, ctx),
                                        DsaPage::Device => self.paint_device(ui, ctx),
                                        DsaPage::Network => self.paint_network(ui, ctx),
                                        DsaPage::Updates => {}
                                        DsaPage::Advanced => self.paint_advanced(ui, ctx),
                                        DsaPage::Logs => self.paint_logs(ui, ctx),
                                        DsaPage::About => {}
                                    }
                                });
                        },
                    );
                });
        }

        /// DSA Settings About block displayed inside the Hive About tab.
        pub fn paint_about_tab(&mut self, ctx: &egui::Context, rect: Rect) {
            self.poll(ctx);
            egui::Area::new(egui::Id::new("dsa-about-details-ui"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.set_clip_rect(rect);
                    ui.set_min_size(rect.size());
                    ui.set_max_size(rect.size());
                    Self::apply_style(ui);
                    let se = self.settings.clone();
                    let svc = jstr(&se, "version");
                    let img = jstr(&se, "android_version");
                    let se_text = if svc.is_empty() { "—" } else { svc };
                    let img_text = if img.is_empty() { "—" } else { img };
                    let dim = Color32::from_rgb(184, 178, 170);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
                            ui.spacing_mut().button_padding = egui::vec2(5.0, 1.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "DSA Settings {}  ·  Service {}  ·  Android {}",
                                    env!("CARGO_PKG_VERSION"),
                                    se_text,
                                    img_text
                                ))
                                .size(8.8)
                                .color(dim),
                            );
                            let btn = |label: &str| {
                                egui::Button::new(egui::RichText::new(label).size(8.8)).small()
                            };
                            if ui
                                .add(btn("Boot"))
                                .on_hover_text("Play boot animation")
                                .clicked()
                            {
                                if let Some(root) = wsa_settings::wsa_install_root() {
                                    let exe = root.join("dsa-app-window.exe");
                                    if exe.is_file() {
                                        let _ = Command::new(&exe)
                                            .arg("--boot-animation")
                                            .current_dir(&root)
                                            .spawn();
                                        self.message = Some((
                                            "Boot animation opened".into(),
                                            Instant::now(),
                                        ));
                                    } else {
                                        self.error = Some((
                                            "dsa-app-window.exe is not installed".into(),
                                            Instant::now(),
                                        ));
                                    }
                                } else {
                                    self.error = Some((
                                        "The DSA Next folder was not found".into(),
                                        Instant::now(),
                                    ));
                                }
                            }
                            if ui.add(btn("Licenses")).clicked() {
                                if let Some(root) = wsa_settings::wsa_install_root() {
                                    let dir = root.join("licenses");
                                    let _ = Command::new("explorer.exe")
                                        .arg(if dir.is_dir() { dir } else { root })
                                        .spawn();
                                }
                            }
                            if ui.add(btn("Folder")).clicked() {
                                if let Some(root) = wsa_settings::wsa_install_root() {
                                    let _ = Command::new("explorer.exe").arg(root).spawn();
                                }
                            }
                            if ui
                                .add(btn("Source"))
                                .on_hover_text("Open DSA source code")
                                .clicked()
                            {
                                wsa_settings::open_url("https://github.com/thisisthepy/DSA");
                            }
                        },
                    );
                });
        }

        fn paint_general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let st = self.status.clone();
            let se = self.settings.clone();
            let state = jstr(&st, "state");
            let start_button = jstr(&st, "start_button").to_string();
            Self::heading(ui, "Android");
            Self::card(ui, |ui| {
                Self::kv(
                    ui,
                    "State",
                    if state.is_empty() { "Unknown" } else { state },
                );
                if let Some(problem) = st
                    .get("problem")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                {
                    ui.colored_label(
                        Color32::from_rgb(255, 170, 140),
                        format!("Problem: {problem}"),
                    );
                }
                if let Some(reason) = st
                    .get("last_reason")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                {
                    Self::kv(ui, "Last stopped", reason);
                }
                if let Some(notice) = st
                    .get("update_notice")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                {
                    ui.colored_label(
                        Color32::from_rgb(170, 200, 255),
                        format!("Update: {notice}"),
                    );
                }
                if let Some(pu) = st.get("program_update").filter(|v| v.is_object()) {
                    Self::kv(
                        ui,
                        "Program update",
                        &format!(
                            "{} {}",
                            jstr(pu, "phase"),
                            jstr(pu, "version")
                        ),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    match start_button.as_str() {
                        "starting" | "restarting" | "stopping" => {
                            ui.add_enabled(false, egui::Button::new(if start_button == "stopping" {
                                "Stopping…"
                            } else if start_button == "restarting" {
                                "Restarting…"
                            } else {
                                "Starting…"
                            }));
                        }
                        "restart" => {
                            if ui.button("Restart Android").clicked() {
                                self.act_refs(
                                    "Restart Android",
                                    &["android", "restart", "--wait", "--timeout", "360", "--json"],
                                    ctx,
                                );
                            }
                        }
                        _ => {
                            if ui.button("Start Android").clicked() {
                                self.act_refs(
                                    "Start Android",
                                    &["start", "--wait", "--timeout", "360", "--json"],
                                    ctx,
                                );
                            }
                        }
                    }
                    if ui.button("Stop").clicked() {
                        self.act_refs(
                            "Stop Android",
                            &["stop", "--wait", "--timeout", "120", "--json"],
                            ctx,
                        );
                    }
                    if ui.button("Freeze now").clicked() {
                        self.act_refs("Freeze Android", &["freeze"], ctx);
                    }
                    if ui
                        .add_enabled(!self.loading, egui::Button::new("Refresh state"))
                        .clicked()
                    {
                        self.loaded_page = None;
                        self.refresh(ctx);
                    }
                });
            });
            ui.add_space(4.0);
            Self::card(ui, |ui| {
                Self::kv(ui, "DSA version", jstr(&se, "version"));
                let av = jstr(&se, "android_version");
                if !av.is_empty() {
                    Self::kv(ui, "Android image", av);
                }
                let signin = jbool_or(&se, "start_at_sign_in", true);
                if Self::toggle(ui, "Start Android at sign-in", signin) {
                    self.set_bool("start-at-sign-in", !signin, ctx);
                }
                if ui.button("Open my log folder").clicked() {
                    if let Some(dir) = se
                        .get("log_dir")
                        .and_then(|x| x.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        let _ = Command::new("explorer.exe").arg(dir).spawn();
                    } else {
                        self.error = Some(("The service did not report a log folder".into(), Instant::now()));
                    }
                }
            });

            let causes: Vec<String> = jarr(&st, "virtualization_causes")
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let fixes: Vec<String> = jarr(&st, "virtualization_fixes")
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            if !causes.is_empty() || !fixes.is_empty() {
                ui.add_space(4.0);
                Self::heading(ui, "Virtualization");
                Self::card(ui, |ui| {
                    if !causes.is_empty() {
                        Self::kv(ui, "Causes reported", &causes.join(", "));
                    }
                    let virt_plan = self
                        .data
                        .get("virt_plan")
                        .filter(|v| v.is_object())
                        .cloned()
                        .unwrap_or(Value::Null);
                    let virt_err = self
                        .data
                        .get("virt_plan_error")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string());
                    if virt_plan.is_object() {
                        let plan = &virt_plan;
                        if let Some(text) = plan
                            .get("confirm")
                            .and_then(|c| c.get("text"))
                            .and_then(|t| t.as_str())
                        {
                            if !text.is_empty() {
                                ui.label(egui::RichText::new(text).size(10.5));
                            }
                        }
                        let args: Vec<String> = jarr(plan, "arguments")
                            .iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect();
                        let can_fix = !args.is_empty() && !jarr(plan, "causes").is_empty();
                        let btn = {
                            let b = jstr(plan, "button");
                            if b.is_empty() { "Fix and restart".to_string() } else { b.to_string() }
                        };
                        if can_fix && ui.button(btn).clicked() {
                            let cli = locate_cli().unwrap_or_else(|| "dsa.exe".into());
                            let par = args
                                .iter()
                                .map(|a| format!("\"{}\"", a.replace('"', "\\\"")))
                                .collect::<Vec<_>>()
                                .join(" ");
                            #[cfg(target_os = "windows")]
                            {
                                let op = wide("runas");
                                let file = wide(&cli);
                                let params = wide(&par);
                                let r = unsafe {
                                    ShellExecuteW(
                                        std::ptr::null_mut(),
                                        op.as_ptr(),
                                        file.as_ptr(),
                                        params.as_ptr(),
                                        std::ptr::null(),
                                        1,
                                    )
                                };
                                if r as isize > 32 {
                                    self.message = Some((
                                        "Windows was asked for administrator approval for the fix".into(),
                                        Instant::now(),
                                    ));
                                } else {
                                    self.error = Some((
                                        "The elevated fix could not be started".into(),
                                        Instant::now(),
                                    ));
                                }
                            }
                            #[cfg(not(target_os = "windows"))]
                            {
                                self.act("Virtualization fix", args, ctx);
                            }
                        }
                    } else if let Some(err) = virt_err {
                        ui.label(egui::RichText::new(err).size(10.5));
                    } else if !fixes.is_empty() {
                        ui.label(
                            egui::RichText::new("Reading the virtualization fix plan…").size(10.5),
                        );
                    }
                });
            }
        }

        fn paint_memory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let mem = self.data.get("memory").cloned().unwrap_or(Value::Null);
            let se = self.settings.clone();
            if let Some(err) = self.data.get("memory_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            }
            let br = mem.get("breakdown").filter(|v| v.is_object());
            if let Some(b) = br {
                let total = jint(b, "total_kb") as u64;
                let private = jint(b, "private_kb") as u64;
                let shared = b.get("shared_kb").and_then(|v| v.as_u64());
                let files = jint(b, "files_kb") as u64;
                Self::card(ui, |ui| {
                    Self::kv(ui, "Total", &fmt_kb(total));
                    Self::kv(ui, "Private", &fmt_kb(private));
                    if let Some(s) = shared {
                        Self::kv(ui, "Shared", &fmt_kb(s));
                    }
                    Self::kv(ui, "Files (standby)", &fmt_kb(files));
                });
                ui.add_space(4.0);
                for part in jarr(b, "parts") {
                    let name = jstr(part, "part");
                    let size = jint(part, "size_kb") as u64;
                    let title = match name {
                        "apps" => "Apps",
                        "system" => "Android system",
                        "kernel" => "Kernel",
                        "programs" => "DSA programs",
                        other => other,
                    };
                    egui::CollapsingHeader::new(format!("{title} — {}", fmt_kb(size)))
                        .id_salt(("mem-part", name))
                        .default_open(name == "apps")
                        .show(ui, |ui| {
                            for row in jarr(part, "rows").iter().take(120) {
                                let label = {
                                    let t = jstr(row, "title");
                                    if t.is_empty() { jstr(row, "about") } else { t }
                                };
                                let text = jstr(row, "text");
                                let presence = jstr(row, "presence");
                                let pkg = jstr(row, "package_name");
                                let row_size = jint(row, "size_kb") as u64;
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{label}  {}",
                                            fmt_kb(row_size)
                                        ))
                                        .size(10.5),
                                    );
                                    if !presence.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!("[{presence}]"))
                                                .size(9.5)
                                                .color(Color32::from_rgb(160, 155, 148)),
                                        );
                                    }
                                    if !pkg.is_empty() {
                                        ui.label(
                                            egui::RichText::new(pkg)
                                                .size(9.5)
                                                .monospace()
                                                .color(Color32::from_rgb(160, 155, 148)),
                                        );
                                    }
                                    if !text.is_empty() {
                                        ui.label(
                                            egui::RichText::new(text)
                                                .size(9.5)
                                                .color(Color32::from_rgb(160, 155, 148)),
                                        );
                                    }
                                });
                            }
                        });
                }
            } else if mem.is_null() {
                ui.label("Reading memory usage…");
            }
            ui.add_space(4.0);
            Self::heading(ui, "Memory limit");
            if self.settings.is_null() {
                ui.label(egui::RichText::new("Reading settings…").size(10.5));
            } else {
            let current = jint(&se, "memory_limit_mb");
            ui.label(
                egui::RichText::new(
                    "The most memory Android may use. Auto leaves it to Windows.",
                )
                .size(10.5),
            );
            let chosen_key = "memory_limit".to_string();
            let entry = self.buf.entry(chosen_key).or_insert_with(|| {
                if current <= 0 {
                    "auto".to_string()
                } else {
                    current.to_string()
                }
            });
            let mut chosen = entry.clone();
            egui::ComboBox::from_id_salt("dsa-mem-limit")
                .selected_text(if chosen == "auto" {
                    "Auto".to_string()
                } else {
                    format!("{} MB", chosen)
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen, "auto".to_string(), "Auto");
                    for mb in [2048, 3072, 4096, 6144, 8192, 12288, 16384] {
                        ui.selectable_value(&mut chosen, mb.to_string(), format!("{mb} MB"));
                    }
                });
            *entry = chosen.clone();
            if ui.button("Apply memory limit").clicked() {
                self.set_val("memory-limit", &chosen, ctx);
            }
            }
            ui.add_space(4.0);
            Self::heading(ui, "Diagnostics");
            let inp = jbool(&se, "input_trace");
            if Self::toggle(ui, "Input trace", inp) {
                self.set_bool("input-trace", !inp, ctx);
            }
            let rt = jbool(&se, "resize_trace");
            if Self::toggle(ui, "Resize trace", rt) {
                self.set_bool("resize-trace", !rt, ctx);
            }
        }

        fn paint_apps(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let list = self.data.get("apps_list").cloned().unwrap_or(Value::Null);
            let aw = self.data.get("app_window").cloned().unwrap_or(Value::Null);
            let running = jbool(&list, "running");
            let list_loaded = list.is_object();
            ui.horizontal_wrapped(|ui| {
                if ui.button("Android app settings").clicked() {
                    self.act_refs("Android settings", &["apps", "settings"], ctx);
                }
                ui.label("Search:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .desired_width(150.0)
                        .hint_text("name or package"),
                );
                if !self.search.is_empty() && ui.button("Clear").clicked() {
                    self.search.clear();
                }
            });
            if let Some(pkg) = &self.focus_app {
                ui.colored_label(
                    Color32::from_rgb(255, 185, 95),
                    format!("Showing app: {pkg}"),
                );
            }
            if let Some(err) = self.data.get("apps_list_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            }
            if list_loaded && !running {
                ui.colored_label(
                    Color32::from_rgb(255, 200, 140),
                    "Android is not running. Start it on the General page to list installed apps.",
                );
            }
            if let Some(pkg) = self.confirm_uninstall.clone() {
                Self::card(ui, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 180, 140),
                        format!("Uninstall {pkg} and its Android data?"),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Uninstall").clicked() {
                            self.confirm_uninstall = None;
                            let p = pkg.as_str();
                            self.act_refs("Uninstall app", &["apps", "uninstall", p, "--json"], ctx);
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_uninstall = None;
                        }
                    });
                });
                ui.add_space(4.0);
            }
            let search = self.search.to_lowercase();
            let mut apps = jarr(&list, "apps").to_vec();
            if let Some(focus) = &self.focus_app {
                if let Some(pos) = apps.iter().position(|a| jstr(a, "package") == focus) {
                    let first = apps.remove(pos);
                    apps.insert(0, first);
                }
                if self.expanded_app.is_none() {
                    self.expanded_app = Some(focus.clone());
                }
            }
            let has_any = !apps.is_empty();
            for app in apps {
                let pkg = jstr(&app, "package").to_string();
                if pkg.is_empty() {
                    continue;
                }
                let raw_label = jstr(&app, "label").to_string();
                let label = if raw_label.is_empty() {
                    pkg.clone()
                } else {
                    raw_label
                };
                if !search.is_empty()
                    && !label.to_lowercase().contains(&search)
                    && !pkg.to_lowercase().contains(&search)
                {
                    continue;
                }
                let focused = self.focus_app.as_deref() == Some(pkg.as_str());
                let size = jint(&app, "app_bytes") as u64
                    + jint(&app, "data_bytes") as u64
                    + jint(&app, "cache_bytes") as u64;
                let version = jstr(&app, "version_name").to_string();
                let system_app = jbool(&app, "system_app");
                let shared_uid = jstr(&app, "shared_user_id").to_string();
                let is_exp = self.expanded_app.as_deref() == Some(pkg.as_str());
                egui::Frame::NONE
                    .fill(if focused {
                        Color32::from_rgba_unmultiplied(255, 185, 95, 22)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 8)
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if is_exp {
                            Color32::from_rgba_unmultiplied(255, 185, 95, 120)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 24)
                        },
                    ))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if focused {
                                ui.colored_label(Color32::from_rgb(255, 185, 95), "▸");
                            }
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&label).size(11.5).strong(),
                                )
                                .truncate(),
                            );
                            ui.label(
                                egui::RichText::new(&pkg)
                                    .size(9.5)
                                    .monospace()
                                    .color(Color32::from_rgb(165, 160, 152)),
                            );
                            if !version.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!("v{version}"))
                                        .size(9.5)
                                        .color(Color32::from_rgb(165, 160, 152)),
                                );
                            }
                            if system_app {
                                ui.label(
                                    egui::RichText::new("system")
                                        .size(9.0)
                                        .color(Color32::from_rgb(190, 170, 120)),
                                );
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Open").clicked() {
                                let p = pkg.clone();
                                self.act_refs("Open app", &["launch", &p], ctx);
                            }
                            if ui.button("App info").clicked() {
                                let p = pkg.clone();
                                self.act_refs("App settings", &["apps", "settings", &p], ctx);
                            }
                            if ui.button("Desktop shortcut").clicked() {
                                let p = pkg.clone();
                                self.act_refs(
                                    "Desktop shortcut",
                                    &["apps", "desktop-shortcut", &p, "--json"],
                                    ctx,
                                );
                            }
                            if ui.button("Uninstall").clicked() {
                                self.confirm_uninstall = Some(pkg.clone());
                            }
                            if ui
                                .button(if is_exp {
                                    "Hide options"
                                } else {
                                    "Window & root options"
                                })
                                .clicked()
                            {
                                self.expanded_app = if is_exp {
                                    None
                                } else {
                                    Some(pkg.clone())
                                };
                            }
                            if size > 0 {
                                ui.label(
                                    egui::RichText::new(fmt_bytes(size))
                                        .size(9.5)
                                        .color(Color32::from_rgb(165, 160, 152)),
                                );
                            }
                        });
                        if is_exp {
                            ui.separator();
                            let ws = aw
                                .get("apps")
                                .and_then(|a| a.as_array())
                                .and_then(|arr| {
                                    arr.iter().find(|w| jstr(w, "package") == pkg.as_str())
                                })
                                .cloned()
                                .unwrap_or(Value::Null);
                            let below = jbool(&ws, "below_title_bar");
                            let contract = jbool(&ws, "title_bar_contract");
                            let mut below_v = below;
                            if ui
                                .checkbox(&mut below_v, egui::RichText::new("Start below the title bar").size(10.5))
                                .changed()
                            {
                                let p = pkg.clone();
                                self.act_refs(
                                    "Below title bar",
                                    &[
                                        "app-window",
                                        &p,
                                        "--below-title-bar",
                                        if below_v { "on" } else { "off" },
                                    ],
                                    ctx,
                                );
                            }
                            let mut contract_v = contract;
                            if ui
                                .checkbox(
                                    &mut contract_v,
                                    egui::RichText::new("Let the app draw in the title bar").size(10.5),
                                )
                                .changed()
                            {
                                let p = pkg.clone();
                                self.act_refs(
                                    "Title bar contract",
                                    &[
                                        "app-window",
                                        &p,
                                        "--title-bar-contract",
                                        if contract_v { "on" } else { "off" },
                                    ],
                                    ctx,
                                );
                            }
                            let reveal = {
                                let r = jstr(&ws, "top_edge_reveal");
                                if r.is_empty() { "default" } else { r }
                            };
                            let mut pick_reveal: Option<&'static str> = None;
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Full-screen top edge").size(10.5));
                                egui::ComboBox::from_id_salt(("dsa-reveal", &pkg))
                                    .selected_text(reveal)
                                    .show_ui(ui, |ui| {
                                        for opt in ["default", "on", "off"] {
                                            if ui.selectable_label(reveal == opt, opt).clicked() {
                                                pick_reveal = Some(match opt {
                                                    "on" => "on",
                                                    "off" => "off",
                                                    _ => "default",
                                                });
                                            }
                                        }
                                    });
                            });
                            if let Some(opt) = pick_reveal {
                                let p = pkg.clone();
                                self.act_refs(
                                    "Top edge reveal",
                                    &["app-window", &p, "--top-edge-reveal", opt],
                                    ctx,
                                );
                            }
                            // Window size / scaling / fullscreen defaults for this app.
                            let fixed_cur = if ws.is_null() {
                                false
                            } else {
                                jbool(&ws, "fixed_size")
                            };
                            let fixed_key = format!("win:{pkg}:fixed");
                            let mut fixed_v = *self
                                .buf
                                .entry(fixed_key.clone())
                                .or_insert_with(|| fixed_cur.to_string())
                                == "true";
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .checkbox(&mut fixed_v, egui::RichText::new("Fixed size").size(10.5))
                                    .changed()
                                {
                                    self.buf.insert(fixed_key.clone(), fixed_v.to_string());
                                }
                                let size_cur = {
                                    let s = ws.get("start_size").and_then(|s| s.as_array());
                                    match s {
                                        Some(a) if a.len() == 2 => format!(
                                            "{}x{}",
                                            a[0].as_i64().unwrap_or(0),
                                            a[1].as_i64().unwrap_or(0)
                                        ),
                                        _ => "auto".to_string(),
                                    }
                                };
                                let size_key = format!("win:{pkg}:size");
                                let entry = self.buf.entry(size_key).or_insert_with(|| size_cur);
                                ui.label(egui::RichText::new("Start size").size(10.5));
                                ui.add(
                                    egui::TextEdit::singleline(entry)
                                        .desired_width(66.0)
                                        .hint_text("auto / WxH"),
                                );
                                let dpi_cur = {
                                    let d = jstr(&ws, "dpi_scaling");
                                    if d.is_empty() { "auto" } else { d }
                                };
                                let dpi_key = format!("win:{pkg}:dpi");
                                let dpi_entry = self.buf.entry(dpi_key).or_insert_with(|| dpi_cur.to_string());
                                egui::ComboBox::from_id_salt(("dsa-dpi", &pkg))
                                    .selected_text(dpi_entry.clone())
                                    .show_ui(ui, |ui| {
                                        for opt in ["auto", "app", "system", "system-forced"] {
                                            ui.selectable_value(dpi_entry, opt.to_string(), opt);
                                        }
                                    });
                            });
                            ui.horizontal_wrapped(|ui| {
                                let fs_cur = {
                                    let v = jstr(&ws, "fullscreen");
                                    if v.is_empty() { "default" } else { v }
                                };
                                let fs_key = format!("win:{pkg}:full");
                                let fs_entry = self.buf.entry(fs_key).or_insert_with(|| fs_cur.to_string());
                                ui.label(egui::RichText::new("Full screen").size(10.5));
                                egui::ComboBox::from_id_salt(("dsa-fs", &pkg))
                                    .selected_text(fs_entry.clone())
                                    .show_ui(ui, |ui| {
                                        for opt in ["default", "screen", "window"] {
                                            ui.selectable_value(fs_entry, opt.to_string(), opt);
                                        }
                                    });
                                let im_cur = {
                                    let v = jstr(&ws, "immersive");
                                    if v.is_empty() { "default" } else { v }
                                };
                                let im_key = format!("win:{pkg}:imm");
                                let im_entry = self.buf.entry(im_key).or_insert_with(|| im_cur.to_string());
                                ui.label(egui::RichText::new("Immersive").size(10.5));
                                egui::ComboBox::from_id_salt(("dsa-imm", &pkg))
                                    .selected_text(im_entry.clone())
                                    .show_ui(ui, |ui| {
                                        for opt in ["default", "screen", "window"] {
                                            ui.selectable_value(im_entry, opt.to_string(), opt);
                                        }
                                    });
                                if ui.button("Apply window options").clicked() {
                                    let fixed = self
                                        .buf
                                        .get(&format!("win:{pkg}:fixed"))
                                        .map(|s| s == "true")
                                        .unwrap_or(fixed_cur);
                                    let size = self
                                        .buf
                                        .get(&format!("win:{pkg}:size"))
                                        .cloned()
                                        .unwrap_or_else(|| "auto".into());
                                    let dpi = self
                                        .buf
                                        .get(&format!("win:{pkg}:dpi"))
                                        .cloned()
                                        .unwrap_or_else(|| "auto".into());
                                    let fs = self
                                        .buf
                                        .get(&format!("win:{pkg}:full"))
                                        .cloned()
                                        .unwrap_or_else(|| "default".into());
                                    let imm = self
                                        .buf
                                        .get(&format!("win:{pkg}:imm"))
                                        .cloned()
                                        .unwrap_or_else(|| "default".into());
                                    let p = pkg.clone();
                                    self.act(
                                        "App window defaults",
                                        vec![
                                            "app-window".into(),
                                            p,
                                            "--fixed-size".into(),
                                            if fixed { "on".into() } else { "off".into() },
                                            "--start-size".into(),
                                            size,
                                            "--dpi-scaling".into(),
                                            dpi,
                                            "--fullscreen".into(),
                                            fs,
                                            "--immersive".into(),
                                            imm,
                                            "--json".into(),
                                        ],
                                        ctx,
                                    );
                                }
                                if ui.button("Reset window").clicked() {
                                    let p = pkg.clone();
                                    self.act_refs(
                                        "Reset app window",
                                        &["app-window", &p, "reset", "--json"],
                                        ctx,
                                    );
                                }
                            });
                            ui.separator();
                            // Root access level.
                            let root_cur = {
                                let r = jstr(&app, "root");
                                if r.is_empty() { "unavailable" } else { r }
                            };
                            let mut pick_root: Option<&'static str> = None;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new("Root access").size(10.5));
                                egui::ComboBox::from_id_salt(("dsa-root", &pkg))
                                    .selected_text(root_cur)
                                    .show_ui(ui, |ui| {
                                        for (opt, text) in [
                                            ("off", "off — su does not exist"),
                                            ("ask", "ask — administrator approval each time"),
                                            ("remember", "remember — approved for 15 minutes"),
                                        ] {
                                            if ui.selectable_label(root_cur == opt, text).clicked() {
                                                pick_root = Some(opt);
                                            }
                                        }
                                    });
                            });
                            if let Some(opt) = pick_root {
                                let p = pkg.clone();
                                self.act_refs(
                                    "App root level",
                                    &["apps", "root", &p, opt, "--json"],
                                    ctx,
                                );
                            }
                            // Run as ARM.
                            let arm = app.get("run_as_arm").cloned().unwrap_or(Value::Null);
                            let arm_on = jbool(&arm, "on");
                            let arm_avail = jbool(&arm, "available");
                            let arm_reason = jstr(&arm, "reason").to_string();
                            let erase_key = format!("arm_erase:{pkg}");
                            let mut erase_v = self.buf.get(&erase_key).map(|s| s == "true").unwrap_or(false);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(if arm_on {
                                        "Runs its ARM code"
                                    } else {
                                        "Runs its x86_64 code"
                                    })
                                    .size(10.5),
                                );
                                if !arm_reason.is_empty() {
                                    ui.label(
                                        egui::RichText::new(format!("({arm_reason})"))
                                            .size(9.5)
                                            .color(Color32::from_rgb(170, 150, 130)),
                                    );
                                }
                                if ui
                                    .add_enabled(
                                        arm_avail,
                                        egui::Button::new(if arm_on {
                                            "Switch to x86_64 code"
                                        } else {
                                            "Switch to ARM code"
                                        }),
                                    )
                                    .clicked()
                                {
                                    let p = pkg.clone();
                                    let mut args: Vec<String> = vec![
                                        "apps".into(),
                                        "run-as-arm".into(),
                                        p,
                                        if arm_on { "off".into() } else { "on".into() },
                                    ];
                                    if erase_v {
                                        args.push("--erase-data".into());
                                    }
                                    args.push("--json".into());
                                    self.act("Run app as ARM", args, ctx);
                                }
                                if ui
                                    .checkbox(
                                        &mut erase_v,
                                        egui::RichText::new("erase app data").size(9.5),
                                    )
                                    .changed()
                                {
                                    self.buf.insert(erase_key.clone(), erase_v.to_string());
                                }
                                if !shared_uid.is_empty() {
                                    ui.label(
                                        egui::RichText::new(format!("shared uid: {shared_uid}"))
                                            .size(9.0)
                                            .color(Color32::from_rgb(160, 155, 148)),
                                    );
                                }
                            });
                        }
                    });
                ui.add_space(3.0);
            }
            if running && !has_any {
                ui.label("No apps found in Android.");
            }
        }

        fn paint_background(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let bg = self.data.get("background").cloned().unwrap_or(Value::Null);
            if let Some(err) = self.data.get("background_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            }
            let se = self.settings.clone();
            let without_asking = jbool(&se, "stop_without_asking");
            let ask = !without_asking;
            if Self::toggle(ui, "Ask before stopping a background app", ask) {
                self.set_bool("stop-without-asking", ask, ctx);
            }
            ui.add_space(3.0);
            Self::heading(ui, "Apps running in the background");
            let apps = jarr(&bg, "apps").to_vec();
            if apps.is_empty() {
                ui.label(
                    egui::RichText::new("No app is running in the background right now.")
                        .size(10.5),
                );
            }
            for app in apps {
                let pkg = jstr(&app, "package").to_string();
                let label = jstr(&app, "label").to_string();
                let title = jstr(&app, "title").to_string();
                let text = jstr(&app, "text").to_string();
                let actions: Vec<String> = jarr(&app, "actions")
                    .iter()
                    .filter_map(|a| a.as_str().map(|s| s.to_string()))
                    .collect();
                Self::card(ui, |ui| {
                    ui.label(
                        egui::RichText::new(if label.is_empty() {
                            pkg.clone()
                        } else {
                            format!("{label} ({pkg})")
                        })
                        .size(11.0)
                        .strong(),
                    );
                    if !title.is_empty() || !text.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("{title} — {text}")).size(10.0),
                        );
                    }
                    if !actions.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("Notification actions: {}", actions.join(", ")))
                                .size(9.5)
                                .color(Color32::from_rgb(160, 155, 148)),
                        );
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Open").clicked() {
                            let p = pkg.clone();
                            self.act_refs("Open background app", &["background", "open", &p], ctx);
                        }
                        if ui.button("Stop").clicked() {
                            let p = pkg.clone();
                            self.act_refs("Stop background app", &["background", "stop", &p], ctx);
                        }
                    });
                });
                ui.add_space(3.0);
            }
            let media = jarr(&bg, "media").to_vec();
            if !media.is_empty() {
                ui.add_space(3.0);
                Self::heading(ui, "Media sessions");
                for m in media {
                    let label = jstr(&m, "label");
                    let title = jstr(&m, "title");
                    let artist = jstr(&m, "artist");
                    let album = jstr(&m, "album");
                    let playback = jstr(&m, "playback");
                    Self::card(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("{label}: {title}"))
                                .size(11.0)
                                .strong(),
                        );
                        let mut line = String::new();
                        if !artist.is_empty() {
                            line.push_str(artist);
                        }
                        if !album.is_empty() {
                            if !line.is_empty() {
                                line.push_str(" — ");
                            }
                            line.push_str(album);
                        }
                        if !playback.is_empty() {
                            if !line.is_empty() {
                                line.push_str("  ·  ");
                            }
                            line.push_str(playback);
                        }
                        if !line.is_empty() {
                            ui.label(egui::RichText::new(line).size(10.0));
                        }
                    });
                    ui.add_space(3.0);
                }
            }
        }

        fn paint_widgets(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            if let Some(stack) = self.stack_with {
                Self::card(ui, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 185, 95),
                        format!("Create widget stack #{stack}: choose a widget below to join it."),
                    );
                    if ui.button("Cancel stack").clicked() {
                        self.stack_with = None;
                    }
                });
                ui.add_space(4.0);
            }
            let w = self.data.get("widgets").cloned().unwrap_or(Value::Null);
            if let Some(err) = self.data.get("widgets_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            }
            let running = jbool(&w, "running");
            let widgets_loaded = w.is_object();
            if widgets_loaded && !running {
                ui.colored_label(
                    Color32::from_rgb(255, 200, 140),
                    "Android is not running. Start it on the General page to browse widgets.",
                );
            }
            Self::heading(ui, "On your desktop");
            let placed = jarr(&w, "widgets").to_vec();
            if placed.is_empty() {
                ui.label(egui::RichText::new("No widget is on your desktop yet.").size(10.5));
            }
            for item in placed {
                let id = jint(&item, "id");
                let label = jstr(&item, "label").to_string();
                let app = jstr(&item, "app").to_string();
                let placement = item.get("placement").cloned().unwrap_or(Value::Null);
                let size = format!(
                    "{}×{} dp at {},{}",
                    jint(&placement, "width_dp"),
                    jint(&placement, "height_dp"),
                    jint(&placement, "x"),
                    jint(&placement, "y")
                );
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "#{id} {}",
                            if label.is_empty() { "Widget" } else { &label }
                        ))
                        .size(11.0)
                        .strong(),
                    );
                    if !app.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("({app})"))
                                .size(9.5)
                                .color(Color32::from_rgb(165, 160, 152)),
                        );
                    }
                    ui.label(
                        egui::RichText::new(size)
                            .size(9.5)
                            .color(Color32::from_rgb(165, 160, 152)),
                    );
                    if ui.button("Settings").clicked() {
                        let id_s = id.to_string();
                        self.act_refs("Widget settings", &["widgets", "settings", &id_s], ctx);
                    }
                    if ui.button("Remove").clicked() {
                        let id_s = id.to_string();
                        self.act_refs("Remove widget", &["widgets", "remove", &id_s], ctx);
                    }
                });
            }
            ui.add_space(4.0);
            Self::heading(ui, "Widgets your apps offer");
            let apps = jarr(&w, "apps").to_vec();
            for app in apps {
                let pkg = jstr(&app, "package").to_string();
                let app_label = jstr(&app, "app").to_string();
                let app_label = if app_label.is_empty() { pkg.clone() } else { app_label };
                ui.label(
                    egui::RichText::new(format!("{app_label} ({pkg})"))
                        .size(11.0)
                        .strong(),
                );
                for widget in jarr(&app, "widgets") {
                    let provider = jstr(widget, "provider").to_string();
                    let label = jstr(widget, "label").to_string();
                    let label = if label.is_empty() { provider.clone() } else { label };
                    let dw = jint(widget, "default_width_dp");
                    let dh = jint(widget, "default_height_dp");
                    let needs_cfg = jbool(widget, "needs_configuration");
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!("• {label}")).size(10.5),
                        );
                        ui.label(
                            egui::RichText::new(format!("{dw}×{dh} dp{}", if needs_cfg { " · needs setup" } else { "" }))
                                .size(9.5)
                                .color(Color32::from_rgb(165, 160, 152)),
                        );
                        if ui.button("Add to desktop").clicked() {
                            if let Some(stack) = self.stack_with {
                                let st = stack.to_string();
                                self.act_refs(
                                    "Add widget to stack",
                                    &["widgets", "add", &provider, "--stack-with", &st],
                                    ctx,
                                );
                            } else {
                                self.act_refs(
                                    "Add widget",
                                    &["widgets", "add", &provider],
                                    ctx,
                                );
                            }
                        }
                    });
                }
                ui.add_space(2.0);
            }
        }

        fn paint_games(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            for (key, label) in [
                ("gamepads_error", "gamepads"),
                ("games_error", "games"),
                ("keymaps_error", "keymaps"),
                ("keymap_look_error", "keymap look"),
            ] {
                if let Some(err) = self.data.get(key).and_then(|v| v.as_str()) {
                    ui.colored_label(
                        Color32::from_rgb(255, 180, 140),
                        format!("{label}: {err}"),
                    );
                }
            }
            Self::heading(ui, "Controllers");
            let pads = self.data.get("gamepads").cloned().unwrap_or(Value::Null);
            if !jbool(&pads, "watched") {
                ui.label(
                    egui::RichText::new("The window manager is not reading controllers now.")
                        .size(10.0)
                        .color(Color32::from_rgb(180, 174, 165)),
                );
            }
            let controllers = jarr(&pads, "controllers").to_vec();
            if controllers.is_empty() {
                ui.label(egui::RichText::new("No controller found.").size(10.5));
            }
            for pad in controllers {
                let key = jstr(&pad, "key").to_string();
                let name = jstr(&pad, "name").to_string();
                let iface = jstr(&pad, "interface").to_string();
                let link = jstr(&pad, "link").to_string();
                let rumble = jbool(&pad, "rumble");
                let android = jbool(&pad, "android");
                let battery = pad.get("battery_percent").and_then(|v| v.as_i64());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&name).size(11.0).strong());
                    ui.label(
                        egui::RichText::new(format!("{iface} · {link}"))
                            .size(9.5)
                            .color(Color32::from_rgb(165, 160, 152)),
                    );
                    if let Some(b) = battery {
                        ui.label(
                            egui::RichText::new(format!("battery {b}%"))
                                .size(9.5)
                                .color(Color32::from_rgb(165, 160, 152)),
                        );
                    }
                    let mut v = android;
                    if ui
                        .checkbox(&mut v, egui::RichText::new("Give to Android").size(10.5))
                        .changed()
                    {
                        self.act_refs(
                            "Controller for Android",
                            &["gamepads", "android", &key, if v { "on" } else { "off" }],
                            ctx,
                        );
                    }
                    if rumble && ui.button("Rumble").clicked() {
                        self.act_refs("Rumble controller", &["gamepads", "rumble", &key], ctx);
                    }
                });
            }
            ui.add_space(4.0);
            Self::heading(ui, "Key mapping");
            let look = self.data.get("keymap_look").cloned().unwrap_or(Value::Null);
            let design_cur = {
                let d = jstr(&look, "design");
                if d.is_empty() { "sf" } else { d }
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Default design").size(10.5));
                for d in ["sf", "tactical", "fantasy", "neon", "casual", "arcade"] {
                    if ui.selectable_label(design_cur == d, d).clicked() {
                        self.act_refs("Default key map design", &["keymap", "design", d], ctx);
                    }
                }
            });
            let hints = jbool_or(&look, "hints", true);
            if Self::toggle(ui, "Show key hints over games", hints) {
                self.act_refs("Key hints", &["keymap", "hints", if hints { "off" } else { "on" }], ctx);
            }
            let effects = jbool_or(&look, "press_effects", true);
            if Self::toggle(ui, "Show press effects", effects) {
                self.act_refs("Press effects", &["keymap", "effects", if effects { "off" } else { "on" }], ctx);
            }
            let maps = self.data.get("keymaps").cloned().unwrap_or(Value::Null);
            for m in jarr(&maps, "maps") {
                let pkg = jstr(m, "package").to_string();
                let label = jstr(m, "label").to_string();
                let on = jbool(m, "on");
                let profile = jstr(m, "profile").to_string();
                let design = jstr(m, "design").to_string();
                let profiles: Vec<String> = jarr(m, "profiles")
                    .iter()
                    .filter_map(|p| p.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
                    .collect();
                let controls = jarr(m, "controls").to_vec();
                Self::card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} ({pkg})",
                                if label.is_empty() { &pkg } else { &label }
                            ))
                            .size(11.0)
                            .strong(),
                        );
                        let mut v = on;
                        if ui.checkbox(&mut v, egui::RichText::new("On").size(10.5)).changed() {
                            self.act_refs(
                                "Key map on/off",
                                &["keymap", if v { "on" } else { "off" }, &pkg],
                                ctx,
                            );
                        }
                        if ui.button("Delete map").clicked() {
                            self.act_refs("Delete key map", &["keymap", "delete", &pkg], ctx);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Profile").size(10.5));
                        egui::ComboBox::from_id_salt(("dsa-km-profile", &pkg))
                            .selected_text(if profile.is_empty() { "default" } else { &profile })
                            .show_ui(ui, |ui| {
                                for prof in &profiles {
                                    if ui.selectable_label(profile == *prof, prof).clicked() {
                                        self.act_refs(
                                            "Use key map profile",
                                            &["keymap", "profile", &pkg, "use", prof],
                                            ctx,
                                        );
                                    }
                                }
                            });
                        let new_key = format!("km:{pkg}:newname");
                        let preset_key = format!("km:{pkg}:preset");
                        let entry = self.buf.entry(new_key).or_default();
                        ui.add(
                            egui::TextEdit::singleline(entry)
                                .desired_width(84.0)
                                .hint_text("new profile"),
                        );
                        let preset_entry = self
                            .buf
                            .entry(preset_key)
                            .or_insert_with(|| "shooter".to_string());
                        egui::ComboBox::from_id_salt(("dsa-km-preset", &pkg))
                            .selected_text(preset_entry.clone())
                            .show_ui(ui, |ui| {
                                for preset in ["shooter", "moba", "action-rpg", "empty"] {
                                    ui.selectable_value(preset_entry, preset.to_string(), preset);
                                }
                            });
                        let new_name = self.buf.get(&format!("km:{pkg}:newname")).cloned().unwrap_or_default();
                        let preset = self.buf.get(&format!("km:{pkg}:preset")).cloned().unwrap_or_else(|| "shooter".into());
                        if ui.button("Add profile").clicked() && !new_name.trim().is_empty() {
                            let n = new_name.trim().to_string();
                            self.act(
                                "Add key map profile",
                                vec![
                                    "keymap".into(),
                                    "profile".into(),
                                    pkg.clone(),
                                    "new".into(),
                                    n,
                                    preset,
                                ],
                                ctx,
                            );
                        }
                        if !profile.is_empty() && ui.button("Remove current").clicked() {
                            let p = profile.clone();
                            self.act_refs(
                                "Delete key map profile",
                                &["keymap", "profile", &pkg, "delete", &p],
                                ctx,
                            );
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Design").size(10.5));
                        egui::ComboBox::from_id_salt(("dsa-km-design", &pkg))
                            .selected_text(if design.is_empty() { "default" } else { &design })
                            .show_ui(ui, |ui| {
                                for d in ["default", "sf", "tactical", "fantasy", "neon", "casual", "arcade"] {
                                    if ui.selectable_label(design == d, d).clicked() {
                                        self.act_refs(
                                            "App key map design",
                                            &["keymap", "design", &pkg, d],
                                            ctx,
                                        );
                                    }
                                }
                            });
                        let export_key = format!("km:{pkg}:export");
                        let default_path = std::env::temp_dir()
                            .join(format!("{pkg}-keymap.json"))
                            .to_string_lossy()
                            .into_owned();
                        let entry = self.buf.entry(export_key).or_insert(default_path);
                        ui.label(egui::RichText::new("Export to").size(10.5));
                        ui.add(egui::TextEdit::singleline(entry).desired_width(150.0));
                        let path = self.buf.get(&format!("km:{pkg}:export")).cloned().unwrap_or_default();
                        if ui.button("Export").clicked() {
                            if profile.is_empty() {
                                self.act_refs("Export key map", &["keymap", "export", &pkg, &path], ctx);
                            } else {
                                self.act_refs(
                                    "Export key map",
                                    &["keymap", "export", &pkg, &path, &profile],
                                    ctx,
                                );
                            }
                        }
                    });
                    if !controls.is_empty() {
                        let joined: Vec<String> = controls
                            .iter()
                            .take(24)
                            .map(|c| {
                                let k = jstr(c, "kind");
                                let l = jstr(c, "label");
                                format!("{k}:{l}")
                            })
                            .collect();
                        ui.label(
                            egui::RichText::new(format!("Controls: {}", joined.join(", ")))
                                .size(9.5)
                                .color(Color32::from_rgb(165, 160, 152)),
                        );
                    }
                });
                ui.add_space(3.0);
            }
            ui.horizontal_wrapped(|ui| {
                let import_key = "km_import_path".to_string();
                let entry = self.buf.entry(import_key).or_default();
                ui.label(egui::RichText::new("Import key map from").size(10.5));
                ui.add(egui::TextEdit::singleline(entry).desired_width(220.0));
                let path = self.buf.get("km_import_path").cloned().unwrap_or_default();
                if ui.button("Import").clicked() && !path.trim().is_empty() {
                    self.act_refs("Import key map", &["keymap", "import", path.trim()], ctx);
                }
            });
            ui.add_space(4.0);
            Self::heading(ui, "Game convenience");
            ui.horizontal(|ui| {
                if ui.button("Select all / none").clicked() {
                    self.act_refs("Select all games", &["games", "select-all"], ctx);
                }
                ui.label(egui::RichText::new("Keep game focus").size(10.0));
            });
            let games = self.data.get("games").cloned().unwrap_or(Value::Null);
            for g in jarr(&games, "apps") {
                let pkg = jstr(g, "package").to_string();
                let label = jstr(g, "label").to_string();
                let keep = jbool(g, "keep_focus");
                let removable = jbool(g, "removable");
                let game = jbool(g, "game");
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} ({pkg})",
                            if label.is_empty() { &pkg } else { &label }
                        ))
                        .size(10.5),
                    );
                    if game {
                        ui.label(
                            egui::RichText::new("game")
                                .size(9.0)
                                .color(Color32::from_rgb(200, 175, 140)),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("added")
                                .size(9.0)
                                .color(Color32::from_rgb(140, 160, 190)),
                        );
                    }
                    let mut v = keep;
                    if ui.checkbox(&mut v, "keep focus").changed() {
                        self.act_refs(
                            "Keep game focus",
                            &["games", "keep-focus", if v { "on" } else { "off" }, &pkg],
                            ctx,
                        );
                    }
                    if removable && ui.button("Remove").clicked() {
                        self.act_refs("Remove game", &["games", "remove", &pkg], ctx);
                    }
                });
            }
            ui.add_space(2.0);
            let addable = self.data.get("games_addable").cloned().unwrap_or(Value::Null);
            let rows = jarr(&addable, "apps").to_vec();
            if !rows.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Add app to the list:").size(10.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .desired_width(140.0)
                            .hint_text("search apps"),
                    );
                });
                let search = self.search.to_lowercase();
                for g in rows {
                    let pkg = jstr(&g, "package").to_string();
                    let label = jstr(&g, "label").to_string();
                    if !search.is_empty()
                        && !label.to_lowercase().contains(&search)
                        && !pkg.to_lowercase().contains(&search)
                    {
                        continue;
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} ({pkg})",
                                if label.is_empty() { &pkg } else { &label }
                            ))
                            .size(10.5),
                        );
                        if ui.button("Add").clicked() {
                            self.act_refs("Add game", &["games", "add", &pkg], ctx);
                        }
                    });
                }
            }
        }

        fn paint_display(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let se = self.settings.clone();
            let gpus = self.data.get("gpus").cloned().unwrap_or(Value::Null);
            Self::heading(ui, "Render GPU");
            let render_cur = {
                let r = jstr(&se, "render_gpu");
                if r.is_empty() { "display" } else { r }
            };
            ui.horizontal_wrapped(|ui| {
                for (opt, text) in [
                    ("display", "GPU of primary monitor"),
                    ("integrated", "Integrated GPU"),
                    ("discrete", "Discrete GPU"),
                ] {
                    if ui.selectable_label(render_cur == opt, text).clicked() {
                        self.set_val("render-gpu", opt, ctx);
                    }
                }
            });
            let named: Vec<String> = jarr(&gpus, "gpus")
                .iter()
                .filter_map(|g| g.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
                .collect();
            if !named.is_empty() {
                ui.label(
                    egui::RichText::new("Named GPUs (click to render on one):")
                        .size(10.0)
                        .color(Color32::from_rgb(180, 174, 165)),
                );
                ui.horizontal_wrapped(|ui| {
                    for g in named {
                        if ui.selectable_label(render_cur == g, &g).clicked() {
                            self.set_val("render-gpu", &g, ctx);
                        }
                    }
                });
            }
            ui.add_space(4.0);
            Self::heading(ui, "Vulkan driver");
            let vk = {
                let v = jstr(&se, "vulkan_driver");
                if v.is_empty() { "auto" } else { v }
            };
            ui.horizontal_wrapped(|ui| {
                for opt in ["auto", "native", "dozen"] {
                    if ui.selectable_label(vk == opt, opt).clicked() {
                        self.set_val("vulkan-driver", opt, ctx);
                    }
                }
            });
            let gs = jstr(&se, "graphics_state");
            let gd = jstr(&se, "graphics_detail");
            if !gs.is_empty() || !gd.is_empty() {
                Self::kv(ui, "Graphics now", &format!("{gs} {gd}").trim());
            }
            ui.add_space(4.0);
            Self::heading(ui, "Window defaults");
            for (name, label, key, def) in [
                ("app-fullscreen", "Clear full-screen request", "app_fullscreen", "screen"),
                ("app-immersive", "Hide bars (immersive)", "app_immersive", "window"),
            ] {
                let cur = {
                    let v = jstr(&se, key);
                    if v.is_empty() { def } else { v }
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(label).size(10.5));
                    for opt in ["screen", "window"] {
                        if ui.selectable_label(cur == opt, opt).clicked() {
                            self.set_val(name, opt, ctx);
                        }
                    }
                });
            }
            let reveal = jbool(&se, "app_top_edge_reveal");
            if Self::toggle(ui, "Show title bar at the top edge of a full-screen app", reveal) {
                self.set_val("app-top-edge-reveal", if reveal { "off" } else { "on" }, ctx);
            }
            let touch = jbool_or(&se, "touch_gestures_off", true);
            if Self::toggle(
                ui,
                "Turn off Windows touch gestures while a DSA app window is in front",
                touch,
            ) {
                self.set_bool("touch-gestures-off", !touch, ctx);
            }
            if let Some(problem) = se
                .get("touch_gestures_problem")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                ui.colored_label(Color32::from_rgb(255, 190, 140), problem.to_string());
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open touch settings").clicked() {
                    wsa_settings::open_url("ms-settings:devices-touch");
                }
                if ui.button("Get the Compatibility Pack").clicked() {
                    wsa_settings::open_url("ms-windows-store://pdp/?ProductId=9NQPSL29BFFF");
                }
                if ui.button("Restart window manager").clicked() {
                    let mut child = Command::new("taskkill");
                    child.args(["/F", "/IM", "dsa-wm.exe"]);
                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        child.creation_flags(CREATE_NO_WINDOW);
                    }
                    let _ = child.status();
                    if let Some(root) = wsa_settings::wsa_install_root() {
                        if let Ok(cli) = std::env::current_exe() {
                            let _ = cli;
                        }
                        let wm = root.join("dsa-wm.exe");
                        if wm.is_file() {
                            let _ = Command::new(wm).current_dir(&root).spawn();
                        }
                    }
                    self.message = Some(("Window manager restarted".into(), Instant::now()));
                }
            });
        }

        fn paint_device(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let dev = self.data.get("device").cloned().unwrap_or(Value::Null);
            if let Some(err) = self.data.get("device_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
                return;
            }
            if !dev.is_object() {
                ui.label(egui::RichText::new("Reading device identity…").size(10.5));
                return;
            }
            ui.label(
                egui::RichText::new(
                    "What Android tells its apps about this device. Changes apply after Android restarts.",
                )
                .size(10.5),
            );
            let chosen = dev.get("chosen").cloned().unwrap_or(Value::Null);
            let effective = dev.get("effective").cloned().unwrap_or(Value::Null);
            let sources = dev.get("sources").cloned().unwrap_or(Value::Null);
            let defaults = dev.get("defaults").cloned().unwrap_or(Value::Null);
            let tv = |s: &str| -> Vec<String> {
                vec![
                    ("manufacturer", "Manufacturer"),
                    ("brand", "Brand"),
                    ("model", "Model"),
                    ("device", "Device"),
                    ("name", "Device name"),
                    ("characteristics", "Characteristics"),
                ]
                .into_iter()
                .filter(|(k, _)| s == "all" || *k == s)
                .map(|(_, l)| l.to_string())
                .collect()
            };
            let _ = tv;
            let keys: [(&str, &str); 12] = [
                ("manufacturer", "Manufacturer"),
                ("brand", "Brand"),
                ("model", "Model"),
                ("device", "Device"),
                ("name", "Device name"),
                ("characteristics", "Characteristics"),
                ("fingerprint.release", "Fingerprint: release"),
                ("fingerprint.id", "Fingerprint: build ID"),
                ("fingerprint.incremental", "Fingerprint: incremental"),
                ("fingerprint.type", "Fingerprint: type"),
                ("fingerprint.tags", "Fingerprint: tags"),
                ("fingerprint", "Whole fingerprint"),
            ];
            Self::card(ui, |ui| {
                for (key, label) in keys {
                    let eff = jstr(&effective, key).to_string();
                    let cur = jstr(&chosen, key).to_string();
                    let src = jstr(&sources, key).to_string();
                    let buf_key = format!("dev:{key}");
                    let mut val_buf = self.buf.get(&buf_key).cloned().unwrap_or_else(|| cur.clone());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(label)
                                .size(10.5)
                                .color(Color32::from_rgb(200, 194, 184)),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut val_buf)
                                .desired_width(if key == "fingerprint" { 220.0 } else { 130.0 })
                                .hint_text(if eff.is_empty() { "(default)" } else { &eff }),
                        );
                        let val = val_buf.clone();
                        if ui.button("Set").clicked() {
                            if val.trim().is_empty() {
                                let key_arg = format!("device.{key}");
                                self.act_refs(
                                    "Reset Android identity field",
                                    &["settings", "reset", &key_arg],
                                    ctx,
                                );
                            } else {
                                let key_arg = format!("device.{key}");
                                let v = val.trim().to_string();
                                self.act_refs(
                                    "Set Android identity",
                                    &["settings", "set", &key_arg, &v],
                                    ctx,
                                );
                            }
                        }
                        if ui.button("Reset").clicked() {
                            let key_arg = format!("device.{key}");
                            self.act_refs(
                                "Reset Android identity field",
                                &["settings", "reset", &key_arg],
                                ctx,
                            );
                        }
                        if !eff.is_empty() {
                            ui.label(
                                egui::RichText::new(format!("now: {eff}"))
                                    .size(9.5)
                                    .color(Color32::from_rgb(150, 160, 180)),
                            );
                        }
                        if src == "computer" {
                            ui.label(
                                egui::RichText::new("[follows PC]")
                                    .size(9.0)
                                    .color(Color32::from_rgb(200, 175, 140)),
                            );
                        }
                    });
                    self.buf.insert(buf_key, val_buf);
                }
                let pc_eff = match effective.get("pc") {
                    Some(Value::Bool(b)) => *b,
                    Some(Value::String(s)) => s != "false" && !s.is_empty(),
                    _ => true,
                };
                let mut pc_v = pc_eff;
                if ui
                    .checkbox(
                        &mut pc_v,
                        egui::RichText::new("Declare this device as a PC to Android").size(10.5),
                    )
                    .changed()
                {
                    self.act_refs(
                        "Set device.pc",
                        &[
                            "settings",
                            "set",
                            "device.pc",
                            if pc_v { "true" } else { "false" },
                        ],
                        ctx,
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Reset all identity").clicked() {
                        self.buf.retain(|k, _| !k.starts_with("dev:"));
                        self.act_refs("Reset Android identity", &["settings", "reset", "device"], ctx);
                    }
                    if ui.button("Restart Android now").clicked() {
                        self.act_refs(
                            "Restart Android",
                            &["android", "restart", "--wait", "--timeout", "360", "--json"],
                            ctx,
                        );
                    }
                });
            });
            ui.add_space(4.0);
            Self::heading(ui, "This computer");
            Self::card(ui, |ui| {
                Self::kv(
                    ui,
                    "PC name",
                    &std::env::var("COMPUTERNAME").unwrap_or_default(),
                );
                for key in ["device_name", "manufacturer", "model", "model_name", "soc_manufacturer", "soc_model"] {
                    let v = {
                        let e = jstr(&effective, key);
                        if e.is_empty() { jstr(&defaults, key) } else { e }
                    };
                    if !v.is_empty() {
                        Self::kv(ui, key, v);
                    }
                }
            });
        }

        fn paint_network(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            if self.settings.is_null() {
                ui.label(egui::RichText::new("Reading network settings…").size(10.5));
                return;
            }
            let se = self.settings.clone();
            let net = se.get("network").cloned().unwrap_or(Value::Null);
            let managed: Vec<String> = jarr(&se, "managed")
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let is_managed = |name: &str| managed.iter().any(|m| m == name);
            let conn = jstr(&net, "connection");
            let mode = jstr(&net, "mode");
            let conn = if conn.is_empty() { "unknown" } else { conn };
            let off = mode == "off" || jbool(&net, "off");
            Self::heading(ui, "Connection");
            Self::card(ui, |ui| {
                Self::kv(ui, "Android network", &format!("{conn}{}", if off { " (off)" } else { "" }));
                let dns: Vec<String> = jarr(&net, "dns_servers")
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                if !dns.is_empty() {
                    Self::kv(ui, "DNS servers", &dns.join(", "));
                }
                let cellular = jbool_or(&se, "cellular", true);
                if Self::toggle(ui, "Use the computer's SIM for calls and texts", cellular) {
                    self.set_bool("cellular", !cellular, ctx);
                }
            });
            ui.add_space(4.0);
            Self::heading(ui, "App ports on localhost");
            let ports = jarr(&net, "ports").to_vec();
            if ports.is_empty() {
                ui.label(egui::RichText::new("No app ports reported.").size(10.5));
            }
            for port in ports {
                let port_no = jint(&port, "port");
                let owner = jstr(&port, "owner").to_string();
                let name = jstr(&port, "name").to_string();
                let open = jbool(&port, "open");
                let host_port = jint(&port, "host_port");
                let udp = jbool(&port, "udp");
                let changeable = jbool(&port, "changeable");
                let listening = jbool(&port, "listening");
                let taken = jbool(&port, "taken");
                let shared = jbool(&port, "shared");
                Self::card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{owner}:{port_no}{} — {name}",
                                if udp { "/udp" } else { "" }
                            ))
                            .size(10.5)
                            .strong(),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "localhost:{host_port}{}{}{}",
                                if open { " [open]" } else { "" },
                                if listening { " [listening]" } else { "" },
                                if taken { " [taken]" } else { "" }
                            ))
                            .size(9.5)
                            .color(Color32::from_rgb(165, 160, 152)),
                        );
                        if shared {
                            ui.label(
                                egui::RichText::new("shared")
                                    .size(9.0)
                                    .color(Color32::from_rgb(200, 175, 140)),
                            );
                        }
                    });
                    if changeable {
                        let proto = format!(
                            "{owner}:{port_no}{}",
                            if udp { "/udp" } else { "" }
                        );
                        let key = format!("port:{owner}:{port_no}:{udp}");
                        let mut hp_buf = self
                            .buf
                            .get(&key)
                            .cloned()
                            .unwrap_or_else(|| host_port.to_string());
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(if open { "Close port" } else { "Open port" }).clicked() {
                                let value = format!(
                                    "{proto}={}:{host_port}",
                                    if open { "off" } else { "on" }
                                );
                                self.set_val("localhost-port", &value, ctx);
                            }
                            ui.label(egui::RichText::new("Host port").size(10.0));
                            ui.add(egui::TextEdit::singleline(&mut hp_buf).desired_width(64.0));
                            if ui.button("Apply port").clicked() {
                                let value = format!("{proto}=on:{}", hp_buf.trim());
                                self.set_val("localhost-port", &value, ctx);
                            }
                        });
                        self.buf.insert(key, hp_buf);
                    }
                });
                ui.add_space(2.0);
            }
            ui.add_space(4.0);
            Self::heading(ui, "Certificates");
            let certs = jbool_or(&se, "host_certificates", true);
            if Self::toggle(ui, "Trust the computer's root certificates in Android", certs) {
                self.set_bool("host-certificates", !certs, ctx);
            }
            for cert in jarr(&se, "imported_certificates") {
                Self::kv(
                    ui,
                    "Certificate",
                    &format!("{} — {}", jstr(cert, "subject"), jstr(cert, "issuer")),
                );
            }
            ui.add_space(4.0);
            Self::heading(ui, "Developer");
            let dev = jbool(&se, "developer_mode");
            let dev_locked = is_managed("developer-mode");
            if dev_locked {
                ui.label(
                    egui::RichText::new("Managed by your organization")
                        .size(9.5)
                        .color(Color32::from_rgb(200, 170, 130)),
                );
            }
            if !dev_locked && Self::toggle(ui, "Developer mode (ADB)", dev) {
                self.set_bool("developer-mode", !dev, ctx);
            }
            let auto = jbool_or(&se, "adb_auto_connect", true);
            if dev_locked {
                Self::kv(ui, "Connect adb automatically", if auto { "on (managed)" } else { "off (managed)" });
            } else if Self::toggle(ui, "Connect adb automatically", auto) {
                self.set_bool("adb-auto-connect", !auto, ctx);
            }
            let auto_state = jstr(&se, "adb_auto_connect_state");
            if !auto_state.is_empty() {
                Self::kv(ui, "ADB auto-connect", auto_state);
            }
            let port = {
                let p = jint(&se, "adb_port");
                if p <= 0 { 58526 } else { p }
            };
            let cmd = format!("adb connect 127.0.0.1:{port}");
            Self::kv(ui, "ADB command", &cmd);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Copy adb command").clicked() {
                    ui.ctx().copy_text(cmd.clone());
                }
                if !dev_locked {
                    let port_key = "adb_port".to_string();
                    let entry = self.buf.entry(port_key).or_insert_with(|| port.to_string());
                    ui.add(egui::TextEdit::singleline(entry).desired_width(64.0));
                    let pval = entry.clone();
                    if ui.button("Set port").clicked() {
                        self.set_val("adb-port", pval.trim(), ctx);
                    }
                }
            });
        }

        #[allow(dead_code)]
        fn paint_updates(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let se = self.settings.clone();
            let av = self.data.get("android_version").cloned().unwrap_or(Value::Null);
            if let Some(err) = self.data.get("android_version_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            } else if av.is_null() {
                ui.label(egui::RichText::new("Reading Android version…").size(10.5));
                return;
            }
            let major = jint(&av, "android_major");
            let version = jstr(&av, "version").to_string();
            let build_id = jstr(&av, "build_id").to_string();
            let patch = jstr(&av, "security_patch").to_string();
            let channel = {
                let c = jstr(&av, "channel");
                if c.is_empty() { "latest".to_string() } else { c.to_string() }
            };
            let target_major = jint(&av, "target_major");
            let on_trial = jbool(&av, "on_trial");
            let notice = jstr(&av, "notice").to_string();
            let pending = jstr(&av, "restart_pending").to_string();
            Self::heading(ui, "Android");
            Self::card(ui, |ui| {
                if major > 0 {
                    Self::kv(ui, "Version", &format!("Android {major} ({version})"));
                } else {
                    Self::kv(ui, "Version", "No Android image installed yet");
                }
                if !build_id.is_empty() {
                    Self::kv(ui, "Build", &build_id);
                }
                if !patch.is_empty() {
                    Self::kv(ui, "Security patch", &patch);
                }
                Self::kv(ui, "Follows", &channel);
                if target_major > 0 && target_major != major {
                    ui.colored_label(
                        Color32::from_rgb(170, 200, 255),
                        format!("Switching to Android {target_major} from the next start."),
                    );
                }
                if on_trial {
                    ui.label(
                        egui::RichText::new("Trial boot")
                            .size(10.0)
                            .color(Color32::from_rgb(200, 180, 140)),
                    );
                }
                if !notice.is_empty() {
                    ui.colored_label(Color32::from_rgb(170, 200, 255), &notice);
                }
                if !pending.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("A downloaded Android image is waiting.")
                                .size(10.5),
                        );
                        if ui.button("Restart Android now").clicked() {
                            self.act_refs(
                                "Restart into Android image",
                                &["android", "restart", "--wait", "--timeout", "360", "--json"],
                                ctx,
                            );
                        }
                    });
                }
            });
            ui.add_space(4.0);
            Self::heading(ui, "Android version channel");
            let supported: Vec<i64> = av
                .get("supported_majors")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                .unwrap_or_default();
            let mut choices: Vec<String> = vec!["latest".to_string()];
            for m in supported {
                choices.push(m.to_string());
            }
            ui.horizontal_wrapped(|ui| {
                for opt in &choices {
                    let label = if opt == "latest" {
                        "Latest supported".to_string()
                    } else {
                        format!("Android {opt}")
                    };
                    if ui.selectable_label(&channel == opt, label).clicked() {
                        if let Ok(n) = opt.parse::<i64>() {
                            if major > 0 && n < major {
                                self.downgrade_confirm = Some(opt.clone());
                                continue;
                            }
                        }
                        self.act_refs("Use Android channel", &["android", "use", opt, "--json"], ctx);
                    }
                }
            });
            if let Some(opt) = self.downgrade_confirm.clone() {
                Self::card(ui, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 180, 140),
                        format!(
                            "Moving to Android {opt} is a downgrade: every user's Android data will be erased."
                        ),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Erase data and switch").clicked() {
                            self.downgrade_confirm = None;
                            self.act_refs(
                                "Switch Android version (erase data)",
                                &["android", "use", &opt, "--erase-data", "--json"],
                                ctx,
                            );
                        }
                        if ui.button("Cancel").clicked() {
                            self.downgrade_confirm = None;
                        }
                    });
                });
            }
            if ui.button("Check for Android image update now").clicked() {
                self.act_refs("Check Android update", &["android", "use", &channel, "--json"], ctx);
            }
            ui.add_space(4.0);
            Self::heading(ui, "DSA updates");
            for (read_key, set_key, label, missing) in [
                ("program_updates", "program-updates", "Update DSA automatically", false),
                ("image_updates", "image-updates", "Update the Android image automatically", false),
                ("prerelease_updates", "prerelease-updates", "Get pre-release versions too", false),
                ("image_auto_restart", "image-auto-restart", "Restart Android by itself into a downloaded image", true),
            ] {
                let on = jbool_or(&se, read_key, missing);
                if Self::toggle(ui, label, on) {
                    self.set_bool(set_key, !on, ctx);
                }
            }
            if jbool(&se, "program_updates_available") {
                ui.label(
                    egui::RichText::new("A newer DSA version is available.")
                        .size(10.5)
                        .color(Color32::from_rgb(170, 200, 255)),
                );
            }
            if jbool(&se, "image_updates_available") {
                ui.label(
                    egui::RichText::new("A newer Android image is available.")
                        .size(10.5)
                        .color(Color32::from_rgb(170, 200, 255)),
                );
            }
            let upd = self.data.get("update").cloned().unwrap_or(Value::Null);
            if let Some(detail) = upd.get("detail").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                ui.label(egui::RichText::new(detail).size(10.0));
            }
            if ui.button("Install the newest DSA version now").clicked() {
                self.act_refs("Update DSA now", &["update", "--json"], ctx);
            }
        }

        fn paint_advanced(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let se = self.settings.clone();
            let managed: Vec<String> = jarr(&se, "managed")
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let locked = |name: &str| managed.iter().any(|m| m == name);
            Self::heading(ui, "DSA behavior");
            if self.settings.is_null() {
                ui.label(egui::RichText::new("Reading settings…").size(10.5));
                return;
            }
            for (read_key, set_key, label, missing) in [
                ("clipboard", "clipboard", "Share the clipboard with Android", true),
                ("links_in_android", "links-in-android", "Open web links in Android apps", false),
                ("file_sharing", "file-sharing", "Share Windows folders with Android", true),
                ("freeze", "freeze", "Freeze Android when no app window is open", false),
                ("arm_translation", "arm-translation", "Run apps built only for ARM", true),
            ] {
                if locked(set_key) {
                    Self::kv(ui, label, "Managed by your organization");
                    continue;
                }
                let on = jbool_or(&se, read_key, missing);
                if Self::toggle(ui, label, on) {
                    self.set_bool(set_key, !on, ctx);
                }
            }
            let sharing = jbool_or(&se, "file_sharing", true);
            if sharing {
                let current: Vec<String> = match se.get("shared_folders").and_then(|v| v.as_array()) {
                    Some(a) => a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
                    None => ["Documents", "Downloads", "Pictures", "Music", "Videos", "Desktop"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Shared folders:").size(10.5));
                    for folder in ["Documents", "Downloads", "Pictures", "Music", "Videos", "Desktop"] {
                        let mut on = current.iter().any(|f| f == folder);
                        if ui.checkbox(&mut on, egui::RichText::new(folder).size(10.5)).changed() {
                            let mut next: Vec<String> = current
                                .iter()
                                .filter(|f| f.as_str() != folder)
                                .cloned()
                                .collect();
                            if on {
                                next.push(folder.to_string());
                            }
                            let ordered: Vec<String> = ["Documents", "Downloads", "Pictures", "Music", "Videos", "Desktop"]
                                .iter()
                                .filter(|f| next.iter().any(|x| x == *f))
                                .map(|s| s.to_string())
                                .collect();
                            let value = if ordered.is_empty() {
                                "none".to_string()
                            } else {
                                ordered.join(",")
                            };
                            self.set_val("shared-folders", &value, ctx);
                        }
                    }
                });
            }
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open Android files in Explorer").clicked() {
                    self.act_refs("Open Android files", &["files", "open", "--json"], ctx);
                }
                let winfsp = self.data.get("winfsp").cloned().unwrap_or(Value::Null);
                let installed = jbool_or(&winfsp, "installed", true);
                if installed {
                    ui.label(egui::RichText::new("WinFsp installed").size(10.0));
                } else if ui.button("Install WinFsp").clicked() {
                    self.act_refs("Install WinFsp", &["files", "install-winfsp"], ctx);
                }
            });
            for (read_key, set_key, label, missing) in [
                ("input_trace", "input-trace", "Write input trace to logs", false),
                ("resize_trace", "resize-trace", "Write resize trace to logs", false),
            ] {
                if locked(set_key) {
                    Self::kv(ui, label, "Managed by your organization");
                    continue;
                }
                let on = jbool_or(&se, read_key, missing);
                if Self::toggle(ui, label, on) {
                    self.set_bool(set_key, !on, ctx);
                }
            }

            ui.add_space(4.0);
            Self::heading(ui, "Root access");
            if locked("root-elevation") {
                Self::kv(ui, "Root elevation", "Managed by your organization");
            } else {
                let root = jbool(&se, "root_elevation");
                if Self::toggle(
                    ui,
                    "Let apps ask for root through administrator approval (applies from next Android start)",
                    root,
                ) {
                    self.set_bool("root-elevation", !root, ctx);
                }
            }
            let approval = {
                let a = jstr(&se, "root_approval");
                if a.is_empty() { "admin" } else { a }
            };
            if jbool(&se, "root_elevation") && !locked("root-approval") {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Approval mode:").size(10.5));
                    for (opt, text) in [
                        ("admin", "Administrator approval"),
                        ("owner", "Only verify it is you"),
                    ] {
                        if ui.selectable_label(approval == opt, text).clicked() {
                            self.set_val("root-approval", opt, ctx);
                        }
                    }
                });
            }

            ui.add_space(4.0);
            Self::heading(ui, "Management");
            let policy = {
                let p = jstr(&se, "install_policy");
                if p.is_empty() { "open" } else { p }
            };
            if locked("install-policy") {
                Self::kv(ui, "Install policy", &format!("{policy} (managed)"));
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Apps installed from APKs:").size(10.5));
                    for (opt, text) in [
                        ("open", "Allow any"),
                        ("no-sideload", "No sideloading"),
                        ("allowlist", "Only allowlisted signers"),
                    ] {
                        if ui.selectable_label(policy == opt, text).clicked() {
                            self.set_val("install-policy", opt, ctx);
                        }
                    }
                });
            }
            let allow_entries: Vec<String> = jarr(&se, "install_allowlist")
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            for e in &allow_entries {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(format!("Allowlist: {e}")).size(10.5));
                    if !locked("install-allowlist") && ui.button("Remove").clicked() {
                        let entry = e.clone();
                        self.act(
                            "Remove allowlist entry",
                            vec![
                                "settings".into(),
                                "set".into(),
                                "install-allowlist-remove".into(),
                                entry,
                            ],
                            ctx,
                        );
                    }
                });
            }
            if !locked("install-allowlist") {
                let key = "allowlist_new".to_string();
                let mut entry_buf = self.buf.get(&key).cloned().unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Add certificate SHA-256 or package:").size(10.5));
                    ui.add(egui::TextEdit::singleline(&mut entry_buf).desired_width(220.0));
                    if ui.button("Add").clicked() && !entry_buf.trim().is_empty() {
                        let v = entry_buf.trim().to_string();
                        entry_buf.clear();
                        self.act(
                            "Add allowlist entry",
                            vec![
                                "settings".into(),
                                "set".into(),
                                "install-allowlist-add".into(),
                                v,
                            ],
                            ctx,
                        );
                    }
                });
                self.buf.insert(key, entry_buf);
            }
            if se.get("alternative_stores_allowed").and_then(|v| v.as_bool()) == Some(false) {
                ui.colored_label(
                    Color32::from_rgb(255, 190, 140),
                    "Alternative stores are disabled by your organization.",
                );
            }
            if se.get("google_play_allowed").and_then(|v| v.as_bool()) == Some(false) {
                ui.colored_label(
                    Color32::from_rgb(255, 190, 140),
                    "Google Play is disabled by your organization.",
                );
            }

            ui.add_space(4.0);
            Self::heading(ui, "Backup (Android app data)");
            let backup = self.data.get("backup").cloned().unwrap_or(Value::Null);
            if let Some(err) = self.data.get("backup_error").and_then(|v| v.as_str()) {
                ui.colored_label(Color32::from_rgb(255, 180, 140), err.to_string());
            }
            if backup.is_object() {
                Self::card(ui, |ui| {
                    let enabled = jbool(&backup, "enabled");
                    let available = jbool(&backup, "available");
                    Self::kv(ui, "Enabled", if enabled { "yes" } else { "no" });
                    if !available {
                        let p = jstr(&backup, "problem");
                        if !p.is_empty() {
                            ui.colored_label(Color32::from_rgb(255, 190, 140), p);
                        }
                    }
                    let folder = jstr(&backup, "folder");
                    if !folder.is_empty() {
                        Self::kv(ui, "Folder", folder);
                    }
                    Self::kv(
                        ui,
                        "Stored",
                        &format!(
                            "{} apps · {}",
                            jint(&backup, "packages"),
                            fmt_bytes(jint(&backup, "size") as u64)
                        ),
                    );
                    let last_error = jstr(&backup, "last_error");
                    if !last_error.is_empty() {
                        ui.colored_label(Color32::from_rgb(255, 160, 140), last_error);
                    }
                    if let Some(km) = backup.get("keymint_key").filter(|v| v.is_object()) {
                        Self::kv(
                            ui,
                            "Key protection",
                            &format!("{} ({})", jstr(km, "description"), jstr(km, "sealed_by")),
                        );
                        let kp = jstr(km, "problem");
                        if !kp.is_empty() {
                            ui.colored_label(Color32::from_rgb(255, 180, 140), kp);
                        }
                    }
                });
                let delete_armed = self.buf.get("backup_delete_armed").map(|s| s == "true").unwrap_or(false);
                let restore_armed = self.buf.get("backup_restore_armed").map(|s| s == "true").unwrap_or(false);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Backup on").clicked() {
                        self.act_refs("Backup on", &["backup", "on"], ctx);
                    }
                    if ui.button("Backup off").clicked() {
                        self.act_refs("Backup off", &["backup", "off"], ctx);
                    }
                    if !delete_armed {
                        if ui.button("Backup off + delete backups…").clicked() {
                            self.buf.insert("backup_delete_armed".into(), "true".into());
                        }
                    } else {
                        if ui.button("Confirm: delete all backups and key").clicked() {
                            self.buf.remove("backup_delete_armed");
                            self.act_refs("Delete backups", &["backup", "off", "--delete-backups"], ctx);
                        }
                        if ui.button("Cancel").clicked() {
                            self.buf.remove("backup_delete_armed");
                        }
                    }
                    if ui.button("Back up now").clicked() {
                        self.act_refs("Back up now", &["backup", "now"], ctx);
                    }
                    if !restore_armed {
                        if ui.button("Restore…").clicked() {
                            self.buf.insert("backup_restore_armed".into(), "true".into());
                        }
                    } else {
                        if ui.button("Confirm: restore backup").clicked() {
                            self.buf.remove("backup_restore_armed");
                            self.act_refs("Restore backup", &["backup", "restore"], ctx);
                        }
                        if ui.button("Cancel").clicked() {
                            self.buf.remove("backup_restore_armed");
                        }
                    }
                    if ui.button("Show recovery key").clicked() {
                        self.act_refs("Show recovery key", &["backup", "key", "show", "--json"], ctx);
                    }
                });
                if let Some(showed) = self.buf.get("recovery_key_shown").cloned() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Recovery key: {showed}"))
                                .size(10.5)
                                .monospace()
                                .color(Color32::from_rgb(230, 220, 170)),
                        );
                        if ui.button("Copy key").clicked() {
                            ui.ctx().copy_text(showed.clone());
                        }
                    });
                }
                let bkey = "backup_key_input".to_string();
                let mut key_buf = self.buf.get(&bkey).cloned().unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Use a recovery key here:").size(10.5));
                    ui.add(
                        egui::TextEdit::singleline(&mut key_buf)
                            .desired_width(240.0)
                            .hint_text("words from Show recovery key"),
                    );
                    if ui.button("Import key").clicked() && !key_buf.trim().is_empty() {
                        let k = key_buf.trim().to_string();
                        key_buf.clear();
                        self.act(
                            "Import recovery key",
                            vec!["backup".into(), "key".into(), "import".into(), k],
                            ctx,
                        );
                    }
                });
                self.buf.insert(bkey, key_buf);
            } else if self.data.contains_key("backup_error") {
                // shown above
            } else {
                ui.label(egui::RichText::new("Reading backup status…").size(10.5));
            }

            ui.add_space(4.0);
            Self::heading(ui, "Google Play");
            let gapps = self.data.get("gapps").cloned().unwrap_or(Value::Null);
            let gp_allowed = se.get("google_play_allowed").and_then(|v| v.as_bool()).unwrap_or(true);
            if !gp_allowed {
                ui.colored_label(
                    Color32::from_rgb(255, 190, 140),
                    "Installing Google Play is disabled by your organization.",
                );
            }
            if let Some(p) = gapps.get("package").filter(|v| v.is_object()) {
                Self::kv(
                    ui,
                    "Package",
                    &format!("{} {} ({})", jstr(p, "variant"), jstr(p, "version"), jstr(p, "arch")),
                );
            }
            if let Some(a) = gapps.get("android").filter(|v| v.is_object()) {
                Self::kv(
                    ui,
                    "In Android",
                    &if jbool(a, "installed") {
                        if jbool(a, "active") { "installed and active" } else { "installed" }
                    } else {
                        "not installed"
                    },
                );
                let did = jstr(a, "device_id");
                if !did.is_empty() {
                    Self::kv(ui, "Google device ID", did);
                }
            }
            if jbool(&gapps, "restart_needed") {
                ui.colored_label(Color32::from_rgb(170, 200, 255), "Restart Android to apply Google Play changes.");
            }
            let blocked = jstr(&gapps, "blocked_by");
            if !blocked.is_empty() {
                ui.colored_label(Color32::from_rgb(255, 190, 140), format!("Blocked by: {blocked}"));
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(gp_allowed, egui::Button::new("Install Google Play"))
                    .clicked()
                {
                    self.act_refs("Install Google Play", &["gapps", "install"], ctx);
                }
                if ui.button("Remove Google Play").clicked() {
                    self.act_refs("Remove Google Play", &["gapps", "remove"], ctx);
                }
                if ui.button("Google terms").clicked() {
                    let url = gapps
                        .get("terms_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("https://policies.google.com/terms");
                    wsa_settings::open_url(url);
                }
                if ui.button("Register device").clicked() {
                    let url = gapps
                        .get("registration_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("https://www.google.com/android/uncertified/");
                    wsa_settings::open_url(url);
                }
            });

            ui.add_space(4.0);
            Self::heading(ui, "Alternative stores");
            let stores = self.data.get("stores").cloned().unwrap_or(Value::Null);
            let allowed = se.get("alternative_stores_allowed").and_then(|v| v.as_bool()).unwrap_or(true);
            for store in jarr(&stores, "stores") {
                let id = jstr(store, "id").to_string();
                let name = jstr(store, "name").to_string();
                let pkg = jstr(store, "package").to_string();
                let installed = jbool(store, "installed");
                let version = jstr(store, "version").to_string();
                let blocked_by = jstr(store, "blocked_by").to_string();
                let homepage = jstr(store, "homepage").to_string();
                ui.horizontal_wrapped(|ui| {
                    let title = if version.is_empty() {
                        name.clone()
                    } else {
                        format!("{name} {version}")
                    };
                    ui.label(egui::RichText::new(title).size(10.5));
                    if installed {
                        if ui.button("Open").clicked() {
                            let p = pkg.clone();
                            self.act_refs("Open store", &["launch", &p], ctx);
                        }
                    } else if ui
                        .add_enabled(allowed && blocked_by.is_empty(), egui::Button::new("Install"))
                        .clicked()
                    {
                        let idc = id.clone();
                        self.act_refs("Install store", &["stores", "install", &idc], ctx);
                    }
                    if !blocked_by.is_empty() {
                        ui.colored_label(
                            Color32::from_rgb(255, 190, 140),
                            format!("blocked by {blocked_by}"),
                        );
                    }
                    if !homepage.is_empty() && ui.button("Website").clicked() {
                        wsa_settings::open_url(&homepage);
                    }
                });
            }

            ui.add_space(4.0);
            Self::heading(ui, "ARM translation");
            let arm = self.data.get("arm").cloned().unwrap_or(Value::Null);
            if arm.is_object() {
                let enabled = jbool_or(&arm, "enabled", true);
                Self::kv(ui, "Setting", if enabled { "enabled" } else { "disabled" });
                if let Some(p) = arm.get("package").filter(|v| v.is_object()) {
                    Self::kv(ui, "Installed package", &format!("{} {}", jstr(p, "name"), jstr(p, "version")));
                }
                if let Some(t) = arm.get("translator").filter(|v| v.is_object()) {
                    Self::kv(
                        ui,
                        "Translator",
                        &format!("{} ({}) {}", jstr(t, "source"), jstr(t, "name"), jstr(t, "version")),
                    );
                }
                if let Some(a) = arm.get("android").filter(|v| v.is_object()) {
                    Self::kv(
                        ui,
                        "In Android",
                        &format!(
                            "{} · {} · {}",
                            if jbool(a, "installed") { "installed" } else { "missing" },
                            if jbool(a, "active") { "active" } else { "inactive" },
                            jstr(a, "abilist")
                        ),
                    );
                }
                if jbool(&arm, "restart_needed") {
                    ui.colored_label(Color32::from_rgb(170, 200, 255), "Restart Android to use the changed translator.");
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Use image default translator").clicked() {
                    self.act_refs("Use default ARM translator", &["arm-translation", "use-default"], ctx);
                }
                if ui.button("Remove ARM translation package").clicked() {
                    self.act_refs("Remove ARM translation", &["arm-translation", "remove"], ctx);
                }
                if jbool(&arm, "google_fetch_available") && ui.button("Fetch Google translator").clicked() {
                    self.act_refs(
                        "Fetch Google ARM translator",
                        &["arm-translation", "fetch", "google", "--yes"],
                        ctx,
                    );
                }
            });

            ui.add_space(4.0);
            Self::heading(ui, "Widevine (DRM)");
            let wv = self.data.get("widevine").cloned().unwrap_or(Value::Null);
            if wv.is_object() {
                Self::kv(ui, "On disk", if jbool(&wv, "on_disk") { "yes" } else { "no" });
                Self::kv(
                    ui,
                    "In running Android",
                    &format!(
                        "{} / {}",
                        if jbool(&wv, "running") { "present" } else { "absent" },
                        if jbool(&wv, "active") { "active" } else { "inactive" }
                    ),
                );
                if let Some(p) = wv.get("package").filter(|v| v.is_object()) {
                    Self::kv(
                        ui,
                        "Package",
                        &format!(
                            "{} {} (Android {} · {})",
                            jstr(p, "apex"),
                            jstr(p, "version"),
                            jint(p, "android_major"),
                            jstr(p, "abi")
                        ),
                    );
                }
                let sl = jstr(&wv, "security_level");
                if !sl.is_empty() {
                    Self::kv(ui, "Security level", sl);
                }
                if jbool(&wv, "restart_needed") {
                    ui.colored_label(Color32::from_rgb(170, 200, 255), "Restart Android to apply Widevine changes.");
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Install Widevine").clicked() {
                    self.act_refs("Install Widevine", &["drm", "widevine", "install", "--yes"], ctx);
                }
                if ui.button("Remove Widevine").clicked() {
                    self.act_refs("Remove Widevine", &["drm", "widevine", "remove"], ctx);
                }
                if ui.button("Google SDK license").clicked() {
                    wsa_settings::open_url("https://developer.android.com/studio/terms");
                }
            });

            ui.add_space(4.0);
            Self::heading(ui, "Reset Android");
            if self.reset_confirm {
                Self::card(ui, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 180, 140),
                        "Erase all Android apps and data? The Android image and DSA settings stay, but all user data is lost.",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Erase Android data").clicked() {
                            self.reset_confirm = false;
                            self.act_refs("Reset Android data", &["reset-data", "--yes"], ctx);
                        }
                        if ui.button("Cancel").clicked() {
                            self.reset_confirm = false;
                        }
                    });
                });
            } else if ui.button("Reset Android data…").clicked() {
                self.reset_confirm = true;
            }
        }

        fn paint_logs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Priority").size(10.5));
                let prios = ["Verbose", "Debug", "Info", "Warning", "Error", "Fatal"];
                let before = self.log_priority;
                egui::ComboBox::from_id_salt("dsa-log-prio")
                    .selected_text(prios[self.log_priority.min(5)])
                    .show_ui(ui, |ui| {
                        for (i, p) in prios.iter().enumerate() {
                            ui.selectable_value(&mut self.log_priority, i, *p);
                        }
                    });
                if before != self.log_priority {
                    self.stop_log_stream();
                    self.log_lines.clear();
                    self.log_retry_at = None;
                }
                if ui.button(if self.log_paused { "Resume" } else { "Pause" }).clicked() {
                    self.log_paused = !self.log_paused;
                    if self.log_paused {
                        self.stop_log_stream();
                    } else {
                        self.log_retry_at = None;
                    }
                }
                if ui.button("Clear").clicked() {
                    self.log_lines.clear();
                }
                ui.label("Filter:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .desired_width(120.0)
                        .hint_text("text or tag"),
                );
            });
            ui.horizontal_wrapped(|ui| {
                let p_key = "diagnostics_path".to_string();
                let entry = self.buf.entry(p_key).or_insert_with(|| {
                    std::env::temp_dir()
                        .join("dsa-diagnostics.zip")
                        .to_string_lossy()
                        .into_owned()
                });
                ui.label(egui::RichText::new("Diagnostics zip").size(10.5));
                ui.add(egui::TextEdit::singleline(entry).desired_width(220.0));
                let path = entry.clone();
                if ui.button("Save diagnostics").clicked() && !path.trim().is_empty() {
                    let p = path.trim().to_string();
                    self.act_refs("Save diagnostics", &["logs", "collect", "-o", &p], ctx);
                }
                if ui.button("Open log folder").clicked() {
                    let se = self.settings.clone();
                    if let Some(dir) = se
                        .get("log_dir")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        let _ = Command::new("explorer.exe").arg(dir).spawn();
                    } else if let Some(root) = wsa_settings::wsa_install_root() {
                        let _ = Command::new("explorer.exe").arg(root).spawn();
                    }
                }
            });
            ui.separator();
            let filter = self.search.to_lowercase();
            ui.label(
                egui::RichText::new(format!(
                    "{} records{}",
                    self.log_lines.len(),
                    if self.log_paused { " · paused" } else { "" }
                ))
                .size(9.5)
                .color(Color32::from_rgb(160, 155, 148)),
            );
            egui::ScrollArea::vertical()
                .id_salt("dsa-log-lines")
                .max_height(240.0)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for line in self.log_lines.iter() {
                        if !filter.is_empty() && !line.to_lowercase().contains(&filter) {
                            continue;
                        }
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(line).monospace().size(9.5),
                            )
                            .wrap(),
                        );
                    }
                });
        }

        #[allow(dead_code)]
        fn paint_about(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
            let se = self.settings.clone();
            Self::heading(ui, "DSA Next");
            Self::card(ui, |ui| {
                ui.label(
                    egui::RichText::new("Desktop Subsystem for Android Next")
                        .size(12.5)
                        .strong(),
                );
                ui.label(egui::RichText::new("Your own DSA build, signed with your keys.").size(10.5));
            });
            ui.add_space(4.0);
            Self::card(ui, |ui| {
                Self::kv(ui, "Settings app version", env!("CARGO_PKG_VERSION"));
                let svc = jstr(&se, "version");
                Self::kv(ui, "DSA service version", if svc.is_empty() { "not reported" } else { svc });
                let img = jstr(&se, "android_version");
                Self::kv(ui, "Android image version", if img.is_empty() { "not reported" } else { img });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Play boot animation").clicked() {
                    if let Some(root) = wsa_settings::wsa_install_root() {
                        let exe = root.join("dsa-app-window.exe");
                        if exe.is_file() {
                            let _ = Command::new(&exe)
                                .arg("--boot-animation")
                                .current_dir(&root)
                                .spawn();
                            self.message = Some(("Boot animation opened".into(), Instant::now()));
                        } else {
                            self.error = Some(("dsa-app-window.exe is not installed".into(), Instant::now()));
                        }
                    } else {
                        self.error = Some(("The DSA Next folder was not found".into(), Instant::now()));
                    }
                }
                if ui.button("Open licenses folder").clicked() {
                    if let Some(root) = wsa_settings::wsa_install_root() {
                        let dir = root.join("licenses");
                        let _ = Command::new("explorer.exe")
                            .arg(if dir.is_dir() { dir } else { root })
                            .spawn();
                    }
                }
                if ui.button("Open install folder").clicked() {
                    if let Some(root) = wsa_settings::wsa_install_root() {
                        let _ = Command::new("explorer.exe").arg(root).spawn();
                    }
                }
                if ui.button("Source code").clicked() {
                    wsa_settings::open_url("https://github.com/thisisthepy/DSA");
                }
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Licensed under GPL-3.0-or-later. Android is a trademark of Google LLC.",
                )
                .size(10.0)
                .color(Color32::from_rgb(180, 174, 165)),
            );
            ui.label(
                egui::RichText::new(
                    "Everything on these pages is also available through `dsa --help`.",
                )
                .size(10.0)
                .color(Color32::from_rgb(180, 174, 165)),
            );
            ui.label(
                egui::RichText::new(
                    "DSA and the original DSA Settings app are the work of their authors; this front end reuses their dsa.exe --json commands.",
                )
                .size(9.5)
                .color(Color32::from_rgb(160, 155, 148)),
            );
        }

        fn paint_uninstall(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, accent: Color32) {
            let pkg = self.uninstall_app.clone().unwrap_or_default();
            if !self.uninstall_started {
                self.uninstall_started = true;
                let (tx, rx) = mpsc::channel();
                self.flow_rx = Some(rx);
                self.flow_kind = 1;
                let p = pkg.clone();
                std::thread::spawn(move || {
                    let info = json(&["apps", "info", p.as_str(), "--json"]).unwrap_or(Value::Null);
                    let res = (|| -> Result<Value, String> {
                        let out = run(&["apps", "uninstall", p.as_str(), "--json"])?;
                        serde_json::from_str(&out)
                            .map_err(|e| format!("dsa returned unreadable JSON: {e}"))
                    })();
                    let _ = tx.send(FlowMsg::Uninstalled(info, res));
                });
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                ui.label(
                    egui::RichText::new(format!("Uninstall {pkg}?"))
                        .size(16.0)
                        .strong()
                        .color(accent),
                );
                let label = jstr(&self.uninstall_info, "label");
                if !label.is_empty() {
                    ui.label(
                        egui::RichText::new(format!(
                            "{label} {}",
                            jstr(&self.uninstall_info, "version_name")
                        ))
                        .size(11.0),
                    );
                }
                ui.add_space(6.0);
                match &self.uninstall_result {
                    None => {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new("Uninstalling in Android (starting Android first when needed)…")
                                .size(11.0),
                        );
                    }
                    Some(Ok(v)) => {
                        if jbool(v, "uninstalled") {
                            ui.label(
                                egui::RichText::new("The app was uninstalled.")
                                    .size(12.0)
                                    .color(Color32::from_rgb(150, 230, 160)),
                            );
                            ui.add_space(6.0);
                            if ui.button("Close").clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        } else {
                            let status = jstr(v, "status");
                            let message = jstr(v, "message");
                            ui.colored_label(
                                Color32::from_rgb(255, 170, 150),
                                format!(
                                    "Android refused the uninstall ({status}){}",
                                    if message.is_empty() { String::new() } else { format!(": {message}") }
                                ),
                            );
                            ui.add_space(6.0);
                            if ui.button("Close").clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    }
                    Some(Err(e)) => {
                        ui.colored_label(
                            Color32::from_rgb(255, 170, 150),
                            format!("Uninstall failed: {e}"),
                        );
                        ui.add_space(6.0);
                        if ui.button("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
            });
        }

        fn paint_install_apk(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, accent: Color32) {
            let path = self.install_apk.clone().unwrap_or_default();
            if !self.apk_info_started {
                self.apk_info_started = true;
                let (tx, rx) = mpsc::channel();
                self.flow_rx = Some(rx);
                self.flow_kind = 2;
                let p = path.clone();
                std::thread::spawn(move || {
                    let res = match locate_cli() {
                        Some(cli) => match run_owned(&cli, &[
                            "apk-info".to_string(),
                            p,
                            "--json".to_string(),
                        ]) {
                            Ok(out) => serde_json::from_str(&out)
                                .map_err(|e| format!("dsa returned unreadable JSON: {e}")),
                            Err(e) => Err(e),
                        },
                        None => Err("dsa.exe was not found (DSA_CLI, install folder or PATH)".into()),
                    };
                    let _ = tx.send(FlowMsg::ApkInfo(res));
                });
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("APK Installer")
                        .size(16.0)
                        .strong()
                        .color(accent),
                );
            });
            ui.label(
                egui::RichText::new(&path)
                    .size(9.5)
                    .monospace()
                    .color(Color32::from_rgb(175, 169, 160)),
            );
            ui.separator();
            let Some(info_res) = self.apk_info.clone() else {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Reading the APK…");
                });
                return;
            };
            let info = match info_res {
                Ok(v) => v,
                Err(e) => {
                    ui.colored_label(
                        Color32::from_rgb(255, 170, 150),
                        format!("Could not read this APK: {e}"),
                    );
                    if ui.button("Close").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    return;
                }
            };
            let label = jstr(&info, "label").to_string();
            let pkg = jstr(&info, "package").to_string();
            let install_kind = jstr(&info, "install").to_string();
            let refused_policy = jstr(&info, "refused_by_policy").to_string();
            Self::card(ui, |ui| {
                Self::kv(ui, "App", if label.is_empty() { &pkg } else { &label });
                Self::kv(ui, "Package", &pkg);
                let ver = format!(
                    "{} ({})",
                    jstr(&info, "version_name"),
                    jint(&info, "version_code")
                );
                Self::kv(ui, "Version", &ver);
                let size = jint(&info, "size") as u64;
                if size > 0 {
                    Self::kv(ui, "Size", &fmt_bytes(size));
                }
                let fmt = jstr(&info, "format");
                let abis: Vec<String> = jarr(&info, "abis")
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                if !fmt.is_empty() || !abis.is_empty() {
                    Self::kv(
                        ui,
                        "Format / ABIs",
                        &format!("{} {}", fmt, abis.join(", ")),
                    );
                }
                let min_a = jstr(&info, "min_android");
                let target_a = jstr(&info, "target_android");
                if !min_a.is_empty() || !target_a.is_empty() {
                    Self::kv(ui, "Android", &format!("min {min_a} · target {target_a}"));
                }
                if let Some(inst) = info.get("installed").filter(|v| v.is_object()) {
                    Self::kv(
                        ui,
                        "Installed now",
                        &format!("{} ({})", jstr(inst, "version_name"), jint(inst, "version_code")),
                    );
                }
                if !install_kind.is_empty() {
                    Self::kv(ui, "Install kind", &install_kind);
                }
                let signer = result_signer(&info);
                if !signer.is_empty() {
                    Self::kv(ui, "Signer SHA-256", &signer);
                }
                let perms = jarr(&info, "permissions").to_vec();
                if !perms.is_empty() {
                    Self::kv(ui, "Permissions", &format!("{} requested", perms.len()));
                    for p in perms.iter().take(8) {
                        let n = jstr(p, "name");
                        let desc = jstr(p, "description");
                        ui.label(
                            egui::RichText::new(format!(
                                "  • {n}{}",
                                if desc.is_empty() { String::new() } else { format!(" — {desc}") }
                            ))
                            .size(9.5),
                        );
                    }
                }
            });
            if !refused_policy.is_empty() {
                ui.colored_label(
                    Color32::from_rgb(255, 180, 140),
                    format!("The computer's install policy refuses this app: {refused_policy}"),
                );
            }
            let blocked = matches!(install_kind.as_str(), "downgrade" | "signature-mismatch");
            if blocked {
                ui.colored_label(
                    Color32::from_rgb(255, 180, 140),
                    "Android would refuse this APK: it is a downgrade or signed with another key.",
                );
            }
            ui.add_space(4.0);
            match &self.apk_install_result {
                None => {
                    if self.apk_install_started {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Installing (starting Android first if needed)…");
                        });
                    } else {
                        let can = !blocked && refused_policy.is_empty();
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(can, egui::Button::new("Install"))
                                .clicked()
                            {
                                self.apk_install_started = true;
                                let p = path.clone();
                                let (tx, rx) = mpsc::channel();
                                self.flow_rx = Some(rx);
                                self.flow_kind = 3;
                                std::thread::spawn(move || {
                                    let res = match locate_cli() {
                                        Some(cli) => match run_owned(&cli, &[
                                            "install".to_string(),
                                            p,
                                            "--json".to_string(),
                                        ]) {
                                            Ok(out) => serde_json::from_str(&out)
                                                .map_err(|e| format!("dsa returned unreadable JSON: {e}")),
                                            Err(e) => Err(e),
                                        },
                                        None => Err("dsa.exe was not found".into()),
                                    };
                                    let _ = tx.send(FlowMsg::ApkInstalled(res));
                                });
                                ctx.request_repaint_after(Duration::from_millis(150));
                            }
                            if ui.button("Cancel").clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    }
                }
                Some(Ok(v)) if jbool(v, "installed") => {
                    ui.colored_label(
                        Color32::from_rgb(150, 230, 160),
                        format!("Installed {}", jstr(v, "message")),
                    );
                    let installed_pkg = {
                        let p = jstr(v, "package");
                        if p.is_empty() { pkg.clone() } else { p.to_string() }
                    };
                    ui.horizontal(|ui| {
                        if !installed_pkg.is_empty() && ui.button("Open app").clicked() {
                            let p = installed_pkg.clone();
                            self.act_refs("Open app", &["launch", &p], ctx);
                        }
                        if ui.button("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                }
                Some(Ok(v)) => {
                    let status = jstr(v, "status");
                    let message = jstr(v, "message");
                    ui.colored_label(
                        Color32::from_rgb(255, 170, 150),
                        format!("Not installed ({status}): {message}"),
                    );
                    if ui.button("Close").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Some(Err(e)) => {
                    let readable = describe_install_error(e);
                    ui.colored_label(Color32::from_rgb(255, 170, 150), readable);
                    if ui.button("Close").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }
    }

    fn result_signer(info: &Value) -> String {
        info.get("signer")
            .and_then(|s| s.get("sha256"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    fn describe_install_error(e: &str) -> String {
        if let Some(rest) = e.strip_prefix("not installed ") {
            format!("Not installed {rest}")
        } else {
            format!("Install failed: {e}")
        }
    }

    fn kill_pid(pid: u32) {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let _ = Command::new("taskkill")
                .args(["/F", "/PID", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
        }
    }

    fn format_log_line(line: &str) -> String {
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            if let Some(d) = v.get("dropped").and_then(|d| d.as_u64()).filter(|d| *d > 0) {
                return format!("--------- {d} records dropped");
            }
            let time = jstr(&v, "time");
            if !time.is_empty() || v.get("message").is_some() {
                return format!(
                    "{} {:>5} {:>5} {} {}: {}",
                    time,
                    jint(&v, "pid"),
                    jint(&v, "tid"),
                    jstr(&v, "priority"),
                    jstr(&v, "tag"),
                    jstr(&v, "message")
                );
            }
        }
        line.to_string()
    }
}

/// DSA Next home card painted when WSA is installed. Replicates WSA's
/// Windows-side System settings: a "Files" row (opens WSA's Files/APK
/// manager through DsaNext.exe) and a "Subsystem Screen Reader" toggle
/// stored in `HKCU\Software\Microsoft\WSA\ScreenReaderEnabled`.
#[allow(dead_code)]
fn paint_wsa_home(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    content_rect: Rect,
    offset: Vec2,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
) {
    let a = alpha.clamp(0.0, 1.0);
    let (_outer, body) = paint_full_section_shell(
        painter,
        content_rect,
        offset,
        a,
        frost,
        "DSA Next Advanced Settings",
    );
    // Each setting lives in its own glass card inside the body card.
    let item_pad = 12.0;
    let item1 = Rect::from_min_max(
        Pos2::new(body.left() + item_pad, body.top() + item_pad),
        Pos2::new(body.right() - item_pad, body.top() + item_pad + 56.0),
    );
    let item2 = Rect::from_min_max(
        Pos2::new(item1.left(), item1.bottom() + 12.0),
        Pos2::new(item1.right(), item1.bottom() + 12.0 + 66.0),
    );
    for card in [item1, item2] {
        let cr = egui::CornerRadius::same(12);
        paint_glass(painter, card, cr, frost(card), 0x1C1C1E, 0.34, a, 0.0);
        painter.rect_stroke(
            card,
            cr,
            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.10), a)),
            egui::StrokeKind::Inside,
        );
    }

    // Row 1: Files -> open WSA's Files/APK manager.
    let row1_y = item1.center().y;
    let row1_lbl = Pos2::new(item1.left() + 42.0, row1_y);
    let row1_btn = Rect::from_min_size(
        Pos2::new(item1.right() - 12.0 - 112.0, row1_y - 13.0),
        Vec2::new(112.0, 26.0),
    );
    let open_resp = ui.interact(
        row1_btn.expand(4.0),
        ui.id().with("wsa-home-files-open"),
        Sense::click(),
    );
    if open_resp.clicked() {
        wsa_settings::open_files();
    }
    if open_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    paint_glass(
        painter,
        row1_btn,
        egui::CornerRadius::same(9),
        frost(row1_btn),
        0x1C1C1E,
        if open_resp.hovered() { 0.50 } else { 0.32 },
        a,
        0.0,
    );
    paint_icon_folder(
        painter,
        Pos2::new(item1.left() + 22.0, row1_y),
        6.5,
        with_alpha(rgb(0xC9C5BF), a),
    );
    glass_text(
        painter,
        row1_lbl,
        Align2::LEFT_CENTER,
        "Files",
        font(12.5, Weight::Medium),
        rgb(0xE8E8EA),
        a,
    );
    glass_text(
        painter,
        Pos2::new(row1_btn.center().x - 6.0, row1_btn.center().y),
        Align2::CENTER_CENTER,
        "Open Files",
        font(11.0, Weight::SemiBold),
        rgb(0xE8E8EA),
        a,
    );
    // Arrow glyph at the right edge of the Open Files button.
    let tip = Pos2::new(row1_btn.right() - 13.0, row1_btn.center().y);
    let arrow = Stroke::new(1.5_f32, with_alpha(rgb(0xFFB95F), a));
    painter.line_segment([tip - Vec2::new(6.5, 0.0), tip], arrow);
    painter.line_segment([tip + Vec2::new(-3.0, -2.6), tip], arrow);
    painter.line_segment([tip, tip + Vec2::new(-3.0, 2.6)], arrow);

    // Row 2: Subsystem Screen Reader toggle.
    let mut enabled = wsa_settings::screen_reader_enabled();
    let track = Rect::from_center_size(
        Pos2::new(item2.right() - 12.0 - 22.0, item2.center().y),
        Vec2::new(44.0, 22.0),
    );
    let toggle_resp = ui.interact(
        track.expand(8.0),
        ui.id().with("wsa-home-screen-reader"),
        Sense::click(),
    );
    if toggle_resp.clicked() {
        enabled = !enabled;
        wsa_settings::set_screen_reader(enabled);
    }
    if toggle_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let (track_tint, track_alpha) = if enabled {
        (0x0A84FF, 0.88)
    } else if toggle_resp.hovered() {
        (0x3A3A3C, 0.55)
    } else {
        (0x1C1C1E, 0.38)
    };
    paint_glass(
        painter,
        track,
        egui::CornerRadius::same(11),
        frost(track),
        track_tint,
        track_alpha,
        a,
        0.0,
    );
    let knob_r = 8.0;
    let knob_x = if enabled {
        track.right() - 11.0
    } else {
        track.left() + 11.0
    };
    let knob_c = Pos2::new(knob_x, track.center().y);
    painter.circle_filled(
        knob_c + Vec2::new(0.0, 0.7),
        knob_r + 0.3,
        rgba(0x000000, 0.22 * a),
    );
    painter.circle_filled(knob_c, knob_r, with_alpha(rgb(0xF7F7F7), a));
    painter.circle_stroke(
        knob_c,
        knob_r,
        Stroke::new(1.0_f32, with_alpha(rgba(0x000000, 0.12), a)),
    );
    paint_icon_screen_reader(
        painter,
        Pos2::new(item2.left() + 22.0, item2.center().y),
        6.8,
        with_alpha(rgb(if enabled { 0xFFB95F } else { 0xC9C5BF }), a),
    );
    glass_text(
        painter,
        Pos2::new(item2.left() + 42.0, item2.center().y - 8.0),
        Align2::LEFT_CENTER,
        "Subsystem Screen Reader",
        font(12.5, Weight::Medium),
        rgb(0xE8E8EA),
        a,
    );
    glass_text(
        painter,
        Pos2::new(item2.left() + 42.0, item2.center().y + 10.0),
        Align2::LEFT_CENTER,
        if enabled { "On" } else { "Off" },
        font(11.0, Weight::Regular),
        if enabled {
            rgb(0xFFB95F)
        } else {
            rgb(0x9A9691)
        },
        a,
    );
}

/// "WSA is not installed" page shown in Apps and Advanced Settings when WSA
/// is missing. Mirrors the intro's app mark + description, then shows a
/// not-installed card and an installer shortcut button in the Next slot.
fn paint_wsa_not_installed(
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    icon: Option<egui::TextureId>,
    acc: Color32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    install_hover: bool,
) {
    let a = alpha.clamp(0.0, 1.0);
    let cx = content.center().x + offset.x;
    let t = content.top() + offset.y;

    // App mark: same artwork + treatment as the installer intro.
    let ir = Rect::from_center_size(Pos2::new(cx, t + 76.0), Vec2::new(66.0, 66.0));
    let icr = egui::CornerRadius::same(16);
    if let Some(id) = icon {
        painter.add(
            egui::epaint::RectShape::filled(ir, icr, Color32::from_white_alpha((a * 255.0).round() as u8))
                .with_texture(id, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))),
        );
    } else {
        paint_glass(painter, ir, icr, frost(ir), 0x0A84FF, 0.22, a, 0.0);
        glass_text(
            painter,
            ir.center(),
            Align2::CENTER_CENTER,
            "DSA",
            font(16.0, Weight::SemiBold),
            rgb(0xEDE6DD),
            a,
        );
    }
    grad_rect(
        painter,
        ir,
        icr,
        with_alpha(rgba(0xFFFFFF, 0.22), a),
        with_alpha(rgba(0xFFFFFF, 0.0), a),
    );
    painter.rect_stroke(
        ir,
        icr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.38), a)),
        egui::StrokeKind::Inside,
    );

    // Same title + description as the installer intro.
    glass_text(
        painter,
        Pos2::new(cx, t + 130.0),
        Align2::CENTER_CENTER,
        "DSA Next",
        font(23.0, Weight::SemiBold),
        rgb(0xEDE6DD),
        a,
    );
    glass_text(
        painter,
        Pos2::new(cx, t + 151.0),
        Align2::CENTER_CENTER,
        "This installer will set up DSA Next",
        font(12.0, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );
    glass_text(
        painter,
        Pos2::new(cx, t + 167.0),
        Align2::CENTER_CENTER,
        "with Android 17 and Google Play Store included.",
        font(12.0, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );

    // Not-installed card (same width as the bottom tab-switch pill).
    let card = Rect::from_min_size(
        Pos2::new(cx - 230.0, t + 180.0),
        Vec2::new(460.0, 158.0),
    );
    let cr = egui::CornerRadius::same(14);
    paint_glass(painter, card, cr, frost(card), 0x18181B, 0.42, a, 1.0);

    let badge = Pos2::new(card.center().x, card.top() + 27.0);
    painter.circle_filled(badge, 12.0, with_alpha(rgba(0xFFB95F, 0.16), a));
    painter.circle_stroke(
        badge,
        12.0,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFB95F, 0.36), a)),
    );
    let badge_glyph = with_alpha(rgb(0xFFB95F), a);
    painter.line_segment(
        [badge + Vec2::new(0.0, -5.0), badge + Vec2::new(0.0, 1.4)],
        Stroke::new(1.7_f32, badge_glyph),
    );
    painter.circle_filled(badge + Vec2::new(0.0, 4.7), 1.1, badge_glyph);

    glass_text(
        painter,
        Pos2::new(card.center().x, card.top() + 55.0),
        Align2::CENTER_CENTER,
        "DSA Next is not installed",
        font(16.5, Weight::SemiBold),
        rgb(0xEDE6DD),
        a,
    );
    glass_text(
        painter,
        Pos2::new(card.center().x, card.top() + 82.0),
        Align2::CENTER_CENTER,
        "DSA Next is not installed on this device.",
        font(12.0, Weight::Regular),
        rgb(0x9A9691),
        a,
    );
    glass_text(
        painter,
        Pos2::new(card.center().x, card.top() + 102.0),
        Align2::CENTER_CENTER,
        "These settings require a working DSA Next installation.",
        font(12.0, Weight::Regular),
        rgb(0x9A9691),
        a,
    );
    glass_text(
        painter,
        Pos2::new(card.center().x, card.top() + 130.0),
        Align2::CENTER_CENTER,
        "Please install DSA Next from the DSA Next Installer tab.",
        font(12.0, Weight::Medium),
        acc,
        a,
    );

    // Installer shortcut button in the same slot/style as the intro's Next.
    let pill = dsa_next_rect(content).translate(offset);
    paint_glass(
        painter,
        pill,
        egui::CornerRadius::same(16),
        frost(pill),
        0x1C1C1E,
        0.46,
        a,
        1.0,
    );
    let seg = Rect::from_min_size(
        Pos2::new(pill.left() + 4.0, pill.top() + 3.0),
        Vec2::new(112.0, 26.0),
    );
    paint_glass(
        painter,
        seg,
        egui::CornerRadius::same(13),
        frost(seg),
        0xFFB95F,
        if install_hover { 0.36 } else { 0.24 },
        a,
        0.0,
    );
    glass_text(
        painter,
        seg.center(),
        Align2::CENTER_CENTER,
        "Install DSA Next",
        font(11.5, Weight::SemiBold),
        if install_hover { rgb(0xFFF1DC) } else { rgb(0xFFD599) },
        a,
    );
}

/// About page: clone of the Checking System layout with the heading
/// changed to "About DSA Next".
fn paint_about(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    icon: Option<egui::TextureId>,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    link_icons: [Option<egui::TextureId>; 4],
) {
    paint_status_page(
        Some(ui),
        painter,
        content,
        offset,
        alpha,
        icon,
        frost,
        "About DSA Next",
        StatusBody::About(link_icons),
    );
}

/// macOS-style rounded app tile: soft drop shadow, vertical brand gradient,
/// top gloss and a fine inner rim. Shared by the About link icons.
fn paint_app_tile(
    painter: &egui::Painter,
    rect: Rect,
    cr: egui::CornerRadius,
    top: u32,
    bot: u32,
    a: f32,
) {
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 1.0)),
        cr,
        with_alpha(rgba(0x000000, 0.38), a),
    );
    grad_rect(
        painter,
        rect,
        cr,
        with_alpha(rgb(top), a),
        with_alpha(rgb(bot), a),
    );
    grad_rect(
        painter,
        rect,
        cr,
        with_alpha(rgba(0xFFFFFF, 0.24), a),
        with_alpha(rgba(0xFFFFFF, 0.0), a),
    );
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(0.8_f32, with_alpha(rgba(0xFFFFFF, 0.30), a)),
        egui::StrokeKind::Inside,
    );
}

/// Filled ellipse (convex polygon fan) for icon silhouettes.
fn fill_ellipse(painter: &egui::Painter, c: Pos2, rx: f32, ry: f32, color: Color32) {
    let mut pts = Vec::with_capacity(20);
    for i in 0..20 {
        let ang = i as f32 * std::f32::consts::TAU / 20.0;
        pts.push(Pos2::new(c.x + ang.cos() * rx, c.y + ang.sin() * ry));
    }
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Website: clean globe / internet glyph (circle + meridians + latitudes).
fn paint_icon_globe(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let rr = r * 0.84;
    painter.circle_stroke(c, rr, Stroke::new(1.25_f32, color));
    // Outer vertical meridian (ellipse outline).
    let rx = r * 0.38;
    let mut mer = Vec::with_capacity(25);
    for i in 0..=24 {
        let ang = i as f32 * std::f32::consts::TAU / 24.0;
        mer.push(Pos2::new(c.x + ang.cos() * rx, c.y + ang.sin() * rr));
    }
    painter.add(egui::Shape::line(mer, Stroke::new(1.0_f32, color)));
    // Equator + two latitude lines, clipped to the circle.
    let lw = Stroke::new(1.0_f32, color);
    painter.line_segment(
        [Pos2::new(c.x - rr, c.y), Pos2::new(c.x + rr, c.y)],
        lw,
    );
    for dy in [-r * 0.42, r * 0.42] {
        let half = (rr * rr - dy * dy).sqrt();
        painter.line_segment(
            [
                Pos2::new(c.x - half, c.y + dy),
                Pos2::new(c.x + half, c.y + dy),
            ],
            lw,
        );
    }
}

/// YouTube: macOS-style red gradient squircle with white play triangle.
fn paint_icon_youtube(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let a = color.a() as f32 / 255.0;
    let tile = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    paint_app_tile(
        painter,
        tile,
        egui::CornerRadius::same((r * 0.52).round() as u8),
        0xFF4B45,
        0xD90000,
        a,
    );
    let white = Color32::from_white_alpha((a * 255.0).round() as u8);
    let tri = vec![
        c + Vec2::new(-r * 0.34, -r * 0.44),
        c + Vec2::new(-r * 0.34, r * 0.44),
        c + Vec2::new(r * 0.48, 0.0),
    ];
    painter.add(egui::Shape::convex_polygon(tri, white, Stroke::NONE));
}

/// GitHub: macOS-style dark charcoal squircle with white octocat silhouette
/// (head, ears and shoulders).
fn paint_icon_github(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let a = color.a() as f32 / 255.0;
    let tile = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    paint_app_tile(
        painter,
        tile,
        egui::CornerRadius::same((r * 0.52).round() as u8),
        0x3B4048,
        0x14171B,
        a,
    );
    let white = Color32::from_white_alpha((a * 255.0).round() as u8);
    // Shoulders
    fill_ellipse(
        painter,
        c + Vec2::new(0.0, r * 0.54),
        r * 0.56,
        r * 0.34,
        white,
    );
    // Head
    let head = c + Vec2::new(0.0, -r * 0.12);
    painter.circle_filled(head, r * 0.46, white);
    // Ears
    for side in [-1.0_f32, 1.0_f32] {
        let ear = vec![
            Pos2::new(head.x + side * r * 0.48, head.y - r * 0.02),
            Pos2::new(head.x + side * r * 0.44, head.y - r * 0.66),
            Pos2::new(head.x + side * r * 0.08, head.y - r * 0.38),
        ];
        painter.add(egui::Shape::convex_polygon(ear, white, Stroke::NONE));
    }
}

/// Buy Me a Coffee: original yellow squircle with white cup, handle and steam.
fn paint_icon_coffee(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let a = color.a() as f32 / 255.0;
    let tile = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    paint_app_tile(
        painter,
        tile,
        egui::CornerRadius::same((r * 0.52).round() as u8),
        0xFFE65C,
        0xFFC400,
        a,
    );
    let white = Color32::from_white_alpha((a * 255.0).round() as u8);
    // Cup body (slightly tapered).
    let cup = vec![
        Pos2::new(c.x - r * 0.60, c.y - r * 0.12),
        Pos2::new(c.x + r * 0.32, c.y - r * 0.12),
        Pos2::new(c.x + r * 0.20, c.y + r * 0.70),
        Pos2::new(c.x - r * 0.48, c.y + r * 0.70),
    ];
    painter.add(egui::Shape::convex_polygon(cup, white, Stroke::NONE));
    // Handle
    let mut arc = Vec::with_capacity(9);
    for k in 0..=8 {
        let ang = -std::f32::consts::FRAC_PI_2
            + (k as f32 / 8.0) * std::f32::consts::PI;
        arc.push(Pos2::new(
            c.x + r * 0.24 + ang.cos() * r * 0.30,
            c.y + r * 0.22 + ang.sin() * r * 0.30,
        ));
    }
    painter.add(egui::Shape::line(arc, Stroke::new(1.35_f32, white)));
    // Three steam wisps
    for dx in [-r * 0.34, -r * 0.12, r * 0.10] {
        let pts = vec![
            Pos2::new(c.x + dx - 0.9, c.y - r * 0.38),
            Pos2::new(c.x + dx + 0.9, c.y - r * 0.58),
            Pos2::new(c.x + dx - 0.9, c.y - r * 0.78),
            Pos2::new(c.x + dx + 0.2, c.y - r * 0.94),
        ];
        painter.add(egui::Shape::line(pts, Stroke::new(0.95_f32, white)));
    }
}

/// Star Repo: macOS-style golden squircle with a white five-point star and a
/// soft drop shadow.
fn paint_icon_star(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let a = color.a() as f32 / 255.0;
    let tile = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    paint_app_tile(
        painter,
        tile,
        egui::CornerRadius::same((r * 0.52).round() as u8),
        0xFFE066,
        0xF5A300,
        a,
    );
    let star_pts = |scale: f32, cy_off: f32| {
        let mut pts = Vec::with_capacity(10);
        for i in 0..10 {
            let ang = -std::f32::consts::FRAC_PI_2
                + i as f32 * std::f32::consts::PI / 5.0;
            let rad = if i % 2 == 0 {
                r * 0.66 * scale
            } else {
                r * 0.29 * scale
            };
            pts.push(Pos2::new(
                c.x + ang.cos() * rad,
                c.y + cy_off + ang.sin() * rad,
            ));
        }
        pts
    };
    let fill_star = |pts: &[Pos2], col: Color32| {
        let center = c + Vec2::new(0.0, r * 0.02);
        for i in 0..10 {
            painter.add(egui::Shape::convex_polygon(
                vec![center, pts[i], pts[(i + 1) % 10]],
                col,
                Stroke::NONE,
            ));
        }
    };
    let shadow = star_pts(1.0, r * 0.10);
    fill_star(&shadow, with_alpha(rgba(0x000000, 0.30), a));
    let white = Color32::from_white_alpha((a * 255.0).round() as u8);
    let star = star_pts(1.0, 0.0);
    fill_star(&star, white);
}

/// Centered "Made with <heart> by MR CYBER" footer, painted on every tab.
fn paint_made_with_footer(
    painter: &egui::Painter,
    cx: f32,
    cy: f32,
    alpha: f32,
    time: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    let left = painter.layout_no_wrap(
        "Made with".to_owned(),
        font(11.5, Weight::Regular),
        rgb(0x9A9691),
    );
    let right = painter.layout_no_wrap(
        "by MR CYBER".to_owned(),
        font(11.5, Weight::SemiBold),
        rgb(0xE8E8EA),
    );
    let heart_w = 13.0_f32;
    let gap = 6.0_f32;
    let total_w = left.size().x + gap + heart_w + gap + right.size().x;
    let x0 = cx - total_w * 0.5;
    let ty = cy - left.size().y * 0.5;
    let shadow = with_alpha(rgba(0x000000, 0.55), a);
    painter.galley_with_override_text_color(Pos2::new(x0, ty + 1.0), left.clone(), shadow);
    painter.galley_with_override_text_color(
        Pos2::new(x0, ty),
        left.clone(),
        with_alpha(rgb(0x9A9691), a),
    );
    let rx = x0 + left.size().x + gap + heart_w + gap;
    painter.galley_with_override_text_color(Pos2::new(rx, ty + 1.0), right.clone(), shadow);
    painter.galley_with_override_text_color(
        Pos2::new(rx, ty),
        right.clone(),
        with_alpha(rgb(0xE8E8EA), a),
    );

    // Blinking red heart icon between "Made with" and "by MR CYBER":
    // a smooth pulse between dim and bright with a slight scale beat.
    let hc = Pos2::new(x0 + left.size().x + gap + heart_w * 0.5, cy - 0.2);
    let pulse = ((time * 5.2).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    let blink = pulse * pulse * (3.0 - 2.0 * pulse);
    let heart_a = a * (0.22 + 0.78 * blink);
    let heart_col = with_alpha(rgb(0xFF453A), heart_a);
    let heart_shadow = with_alpha(rgba(0x000000, 0.35), heart_a);
    let halo_a = a * 0.16 * blink;
    if halo_a > 0.01 {
        painter.circle_filled(hc, 7.2, with_alpha(rgb(0xFF453A), halo_a));
    }
    let scale = 0.88 + 0.18 * blink;
    let heart_r = 3.1_f32 * scale;
    for (col, dy) in [(heart_shadow, 1.0_f32), (heart_col, 0.0_f32)] {
        let c = hc + Vec2::new(0.0, dy);
        painter.circle_filled(c + Vec2::new(-3.0 * scale, -1.3 * scale), heart_r, col);
        painter.circle_filled(c + Vec2::new(3.0 * scale, -1.3 * scale), heart_r, col);
        painter.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(-5.95 * scale, 0.0),
                c + Vec2::new(5.95 * scale, 0.0),
                c + Vec2::new(0.0, 6.1 * scale),
            ],
            col,
            Stroke::NONE,
        ));
    }
}

/// Tiny glowing four-point sparkle used as a decorative glyph.
fn paint_sparkle(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let w = (r * 0.24).max(0.5);
    let vert = vec![
        c + Vec2::new(0.0, -r),
        c + Vec2::new(w, 0.0),
        c + Vec2::new(0.0, r),
        c + Vec2::new(-w, 0.0),
    ];
    let horiz = vec![
        c + Vec2::new(-r, 0.0),
        c + Vec2::new(0.0, -w),
        c + Vec2::new(r, 0.0),
        c + Vec2::new(0.0, w),
    ];
    painter.add(egui::Shape::convex_polygon(vert, color, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(horiz, color, Stroke::NONE));
}

/// Small folder glyph for the Files row.
fn paint_icon_folder(painter: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let body = Rect::from_min_max(
        Pos2::new(c.x - s, c.y - s * 0.55),
        Pos2::new(c.x + s, c.y + s * 0.82),
    );
    painter.rect_stroke(
        body,
        egui::CornerRadius::same(2),
        Stroke::new(1.25_f32, color),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [Pos2::new(c.x - s, c.y - s * 0.12), Pos2::new(c.x + s, c.y - s * 0.12)],
        Stroke::new(1.0_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(c.x - s, c.y - s * 0.55),
            Pos2::new(c.x - s * 0.32, c.y - s * 0.55),
        ],
        Stroke::new(1.6_f32, color),
    );
}

/// Small speaker-with-waves glyph for the Subsystem Screen Reader row.
fn paint_icon_screen_reader(painter: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let box_r = Rect::from_min_max(
        Pos2::new(c.x - s * 0.95, c.y - s * 0.34),
        Pos2::new(c.x - s * 0.35, c.y + s * 0.34),
    );
    painter.rect_filled(box_r, egui::CornerRadius::ZERO, color);
    let cone = vec![
        Pos2::new(c.x - s * 0.35, c.y - s * 0.34),
        Pos2::new(c.x + s * 0.08, c.y - s * 0.82),
        Pos2::new(c.x + s * 0.08, c.y + s * 0.82),
        Pos2::new(c.x - s * 0.35, c.y + s * 0.34),
    ];
    painter.add(egui::Shape::convex_polygon(cone, color, Stroke::NONE));
    let stroke = Stroke::new(1.2_f32, color);
    let cx = c.x + s * 0.18;
    for r in [0.42_f32, 0.80_f32] {
        let rad = s * r;
        let mut pts = Vec::with_capacity(7);
        for i in 0..=6 {
            let ang = -0.8 + 1.6 * i as f32 / 6.0;
            pts.push(Pos2::new(cx + rad * ang.cos(), c.y + rad * ang.sin()));
        }
        painter.add(egui::Shape::line(pts, stroke));
    }
}

/// Requirements card on the intro step (zero-offset geometry; callers add
/// the tab-switch `offset`).
fn wsa_card_rect(content: Rect, offset: Vec2) -> Rect {
    Rect::from_min_size(
        Pos2::new(content.center().x - 230.0 + offset.x, content.top() + 180.0 + offset.y),
        Vec2::new(460.0, 170.0),
    )
}

/// Rect of the intro step's Next card — a compact glassic tab-pill card
/// sitting just above the bottom tab-switch pill, right-aligned with the
/// 460 px requirements card + bottom tab pill (both end at center + 230).
fn dsa_next_rect(content: Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(content.center().x + 230.0 - 120.0, content.bottom() - 84.0),
        Vec2::new(120.0, 32.0),
    )
}

/// Content painted inside the body card of `paint_status_page`.
enum StatusBody<'a> {
    /// About page description + external link pill.
    About([Option<egui::TextureId>; 4]),
    /// Step 1 System Check: Windows, BIOS, features, WSA status.
    SystemScan {
        result: Option<&'a syscheck::ScanResult>,
        progress: Option<&'a syscheck::ScanProgress>,
        checking: bool,
        time: f32,
    },
    /// Step 2 Setup Your PC: the 6-step virtualization bypass.
    SetupPc {
        result: Option<&'a syscheck::CheckResult>,
        progress: Option<&'a syscheck::CheckProgress>,
        checking: bool,
        time: f32,
    },
    /// Step 3 Install WSA / DSA Next Update: manifest file checker + actions.
    FileSync {
        state: &'a filesync::State,
        mode: filesync::ViewMode,
        action: &'a mut filesync::UiAction,
        time: f32,
    },
}

/// Draw one status row list inside the body card (shared by System Check and
/// Setup Your PC). Each item is (label, value, colour, busy pulse).
fn paint_status_rows(
    painter: &egui::Painter,
    body_card: Rect,
    a: f32,
    time: f32,
    items: &[(&str, &str, Color32, bool)],
) {
    let row_h = 27.0_f32;
    let count = items.len() as f32;
    let top = body_card.top() + ((body_card.height() - row_h * count) * 0.5).max(8.0);
    let left_x = body_card.left() + 16.0;
    let right_x = body_card.right() - 16.0;
    for (row_i, (label, value, col, busy)) in items.iter().enumerate() {
        let cy = top + row_h * row_i as f32 + row_h * 0.5;
        if row_i > 0 {
            let ly = top + row_h * row_i as f32;
            painter.line_segment(
                [Pos2::new(left_x, ly), Pos2::new(right_x, ly)],
                Stroke::new(0.6_f32, with_alpha(rgba(0xFFFFFF, 0.07), a)),
            );
        }
        glass_text(
            painter,
            Pos2::new(left_x, cy),
            Align2::LEFT_CENTER,
            label,
            font(11.0, Weight::Medium),
            rgb(0xEDE6DD),
            a,
        );
        let vw = painter
            .layout_no_wrap(
                (*value).to_owned(),
                font(10.5, Weight::SemiBold),
                *col,
            )
            .size()
            .x;
        let pulse = if *busy {
            (0.55 + 0.45 * ((time * 4.5 + row_i as f32 * 0.5).sin() * 0.5 + 0.5)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let dot_c = Pos2::new(right_x - vw - 9.0, cy);
        painter.circle_filled(dot_c, 2.8, with_alpha(*col, a * pulse));
        if *busy {
            painter.circle_stroke(
                dot_c,
                4.5,
                Stroke::new(0.9_f32, with_alpha(*col, a * 0.35 * pulse)),
            );
        }
        glass_text(
            painter,
            Pos2::new(right_x, cy),
            Align2::RIGHT_CENTER,
            value,
            font(10.5, Weight::SemiBold),
            *col,
            a,
        );
    }
}

/// Body of the Install WSA / DSA Next Update pages: online summary, overall
/// download/update pill, scrollable manifest file list with per-file buttons.
fn paint_file_sync_body(
    mut ui: Option<&mut egui::Ui>,
    painter: &egui::Painter,
    body_card: Rect,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    a: f32,
    time: f32,
    state: &filesync::State,
    mode: filesync::ViewMode,
    action: &mut filesync::UiAction,
) {
    use filesync::EntryStatus;
    let a = a.clamp(0.0, 1.0);
    let green = rgb(0x7EE2A8);
    let amber = rgb(0xFFB95F);
    let honey = rgb(0xFFD599);
    let muted = rgb(0x9A9691);
    let coral = rgb(0xFF6B62);
    let white = rgb(0xEDE6DD);

    let checking = state.phase == filesync::Phase::Checking || state.phase == filesync::Phase::Idle;
    let syncing = state.phase == filesync::Phase::Syncing;
    let offline = state.online == Some(false);
    let summary_text: String = if checking {
        let dots = match ((time * 2.5) as usize) % 4 {
            0 => "",
            1 => ".",
            2 => "..",
            _ => "...",
        };
        format!("Checking files{}", dots)
    } else if syncing {
        format!(
            "Downloading and verifying · {}%  |  {}  |  ETA {}",
            (state.overall_progress * 100.0).round() as i32,
            state.speed_text(),
            state.eta_text()
        )
    } else if offline {
        "Offline · no files verified".to_string()
    } else if !state.entries.is_empty() {
        format!(
            "{} Verified · {} Missing · {} Invalid · {} Update · {} Downgrade",
            state.verified_count,
            state.missing_count,
            state.invalid_count,
            state.update_count,
            state.downgrade_count
        )
    } else if state.error.is_some() {
        "Unable to check files".to_string()
    } else {
        "Ready".to_string()
    };
    let summary_col = if checking || syncing {
        honey
    } else if offline {
        coral
    } else {
        white
    };
    // Summary counts + destination root inside their own header-style glass
    // card, visually separated from the scrollable file list below.
    let info_left = body_card.left() + 8.0;
    let info_right = body_card.right() - 8.0;
    let info_pad_x = 12.0_f32;
    let dest_text = format!("Destination: {}", state.destination_display());
    let dest_col = with_alpha(rgb(0xB8B2AA), a);
    let dest_wrap = (info_right - info_left - info_pad_x * 2.0).max(80.0);
    let dest_galley = painter.layout(
        dest_text,
        font(9.0, Weight::Medium),
        dest_col,
        dest_wrap,
    );
    // Manifest update statement (release message, or the fix statement for
    // fix builds) shown whenever updates are available.
    let stmt_galley = state
        .manifest
        .as_ref()
        .filter(|_| state.update_count > 0)
        .map(|m| m.update_statement(false).trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|text| {
            painter.layout(
                text,
                font(9.0, Weight::Medium),
                with_alpha(honey, a),
                dest_wrap,
            )
        });
    let stmt_h = stmt_galley
        .as_ref()
        .map(|g| g.size().y + 3.0)
        .unwrap_or(0.0);
    let summary_line_h = 13.0_f32;
    let info_top = body_card.top() + 8.0;
    let info_h = 9.0 + summary_line_h + 3.0 + stmt_h + dest_galley.size().y + 9.0;
    let info_card = Rect::from_min_size(
        Pos2::new(info_left, info_top),
        Vec2::new(info_right - info_left, info_h),
    );
    paint_glass(
        painter,
        info_card,
        egui::CornerRadius::same(10),
        frost(info_card),
        0x1C1C1E,
        0.46,
        a,
        0.0,
    );
    let summary_left = info_card.left() + info_pad_x;
    let summary_right = info_card.right() - info_pad_x;
    let summary_y = info_card.top() + 9.0 + summary_line_h * 0.5;
    let summary_clip = Rect::from_min_max(
        Pos2::new(summary_left, info_card.top() + 5.0),
        Pos2::new(
            summary_right,
            info_card.top() + 9.0 + summary_line_h + 1.0,
        ),
    );
    let sp = painter.with_clip_rect(summary_clip);
    glass_text(
        &sp,
        Pos2::new(summary_left, summary_y),
        Align2::LEFT_CENTER,
        &summary_text,
        font(10.0, Weight::Medium),
        summary_col,
        a,
    );
    if let Some(g) = stmt_galley {
        painter.galley(
            Pos2::new(summary_left, info_card.top() + 9.0 + summary_line_h + 3.0),
            g,
            honey,
        );
    }
    let dest_pos = Pos2::new(
        summary_left,
        info_card.top() + 9.0 + summary_line_h + 3.0 + stmt_h,
    );
    painter.galley(
        dest_pos + Vec2::new(0.0, 1.0),
        dest_galley.clone(),
        with_alpha(rgba(0x000000, 0.45), a),
    );
    painter.galley(dest_pos, dest_galley.clone(), dest_col);

    // Scrollable file list lives in its own separate glass card below the
    // summary/destination card.
    let list_card = Rect::from_min_max(
        Pos2::new(body_card.left() + 8.0, info_card.bottom() + 8.0),
        Pos2::new(body_card.right() - 8.0, body_card.bottom() - 8.0),
    );
    paint_glass(
        painter,
        list_card,
        egui::CornerRadius::same(10),
        frost(list_card),
        0x1C1C1E,
        0.42,
        a,
        0.0,
    );
    let list_rect = Rect::from_min_max(
        Pos2::new(list_card.left() + 6.0, list_card.top() + 4.0),
        Pos2::new(list_card.right() - 6.0, list_card.bottom() - 4.0),
    );
    if checking && state.entries.is_empty() {
        let base = match mode {
            filesync::ViewMode::Install => "Checking files from manifest",
            filesync::ViewMode::Update => "Checking Update",
        };
        let dots = match ((time * 2.5) as usize) % 4 {
            0 => "",
            1 => ".",
            2 => "..",
            _ => "...",
        };
        glass_text(
            painter,
            list_rect.center(),
            Align2::CENTER_CENTER,
            &format!("{}{}", base.trim_end_matches('.'), dots),
            font(11.0, Weight::Medium),
            honey,
            a,
        );
        return;
    }

    let visible: Vec<usize> = (0..state.entries.len()).collect();
    if visible.is_empty() {
        let (msg, col) = if state.entries.is_empty() {
            (
                state
                    .error
                    .as_deref()
                    .unwrap_or("No files found in manifest"),
                coral,
            )
        } else if mode == filesync::ViewMode::Update {
            ("All files are up to date", green)
        } else {
            ("All files verified", green)
        };
        glass_text(
            painter,
            list_rect.center(),
            Align2::CENTER_CENTER,
            msg,
            font(10.5, Weight::Medium),
            col,
            a,
        );
        action.list_max = Some(0.0);
        return;
    }

    let row_h = 27.0_f32;
    let content_h = visible.len() as f32 * row_h;
    let max_scroll = (content_h - list_rect.height()).max(0.0);
    action.list_max = Some(max_scroll);
    let scroll = state.list_scroll.clamp(0.0, max_scroll);
    if let Some(ui) = ui.as_deref_mut() {
        let hover_resp = ui.interact(list_card, ui.id().with("fs-list-area"), Sense::hover());
        if hover_resp.hovered() {
            let dy = ui.ctx().input(|i| i.smooth_scroll_delta.y);
            if dy.abs() > 0.0 {
                action.scroll_delta -= dy;
            }
        }
    }

    let lp = painter.with_clip_rect(list_rect);
    let right = list_rect.right() - 10.0;
    for (vis_i, &idx) in visible.iter().enumerate() {
        let row_top = list_rect.top() + vis_i as f32 * row_h - scroll;
        if row_top + row_h < list_rect.top() - 1.0 || row_top > list_rect.bottom() + 1.0 {
            continue;
        }
        let row_rect = Rect::from_min_max(
            Pos2::new(list_rect.left(), row_top),
            Pos2::new(list_rect.right(), row_top + row_h),
        );
        let cy = row_rect.center().y;
        if vis_i > 0 {
            lp.line_segment(
                [
                    Pos2::new(row_rect.left(), row_top),
                    Pos2::new(right, row_top),
                ],
                Stroke::new(0.6_f32, with_alpha(rgba(0xFFFFFF, 0.07), a)),
            );
        }
        let Some(entry) = state.entries.get(idx) else {
            continue;
        };
        let prog = state.row_progress.get(idx);
        let failed = prog.and_then(|p| p.error.as_ref());
        let status_hex: u32 = match entry.status {
            EntryStatus::Verified => 0x7EE2A8,
            EntryStatus::Missing => 0x8E8E93,
            EntryStatus::Invalid => 0xFF6B62,
            EntryStatus::Update => 0xFFB95F,
            EntryStatus::Downgrade => 0x8FB4FF,
        };
        let status_text_col = match entry.status {
            EntryStatus::Verified => green,
            EntryStatus::Missing => rgb(0xC9C5BF),
            EntryStatus::Invalid => rgb(0xFFB0AA),
            EntryStatus::Update => honey,
            EntryStatus::Downgrade => rgb(0xB8CEFF),
        };
        let status_col = match entry.status {
            EntryStatus::Verified => green,
            EntryStatus::Missing => muted,
            EntryStatus::Invalid => coral,
            EntryStatus::Update => honey,
            EntryStatus::Downgrade => rgb(0x9DBBFF),
        };
        lp.circle_filled(
            Pos2::new(row_rect.left() + 8.0, cy),
            2.7,
            with_alpha(status_col, a),
        );
        // File name on the left, repository-relative folder path tucked just
        // left of the status / action button on the right.
        let paint_name_and_folder = |action_left: f32| {
            let name_left = row_rect.left() + 17.0;
            let path_right = (action_left - 8.0).max(name_left + 24.0);
            let max_path_w =
                108.0_f32.min(((path_right - name_left - 52.0) * 0.45).max(0.0));
            let mut name_right = action_left - 6.0;
            if max_path_w >= 22.0 && !entry.display_folder.is_empty() {
                let path_font = font(8.6, Weight::Medium);
                let path_col = with_alpha(rgb(0x9A9691), a);
                let pw = painter
                    .layout_no_wrap(entry.display_folder.clone(), path_font.clone(), path_col)
                    .size()
                    .x;
                let w = pw.min(max_path_w);
                let path_left = path_right - w;
                let path_clip = Rect::from_min_max(
                    Pos2::new(path_left, row_rect.top()),
                    Pos2::new(path_right, row_rect.bottom()),
                )
                .intersect(list_rect);
                let pp = lp.with_clip_rect(path_clip);
                glass_text(
                    &pp,
                    Pos2::new(path_right, cy),
                    Align2::RIGHT_CENTER,
                    &entry.display_folder,
                    path_font,
                    rgb(0x9A9691),
                    a,
                );
                name_right = path_left - 7.0;
            }
            let text_clip = Rect::from_min_max(
                Pos2::new(name_left, row_rect.top()),
                Pos2::new(name_right.max(name_left + 30.0), row_rect.bottom()),
            )
            .intersect(list_rect);
            let tp = lp.with_clip_rect(text_clip);
            glass_text(
                &tp,
                Pos2::new(name_left, cy),
                Align2::LEFT_CENTER,
                &entry.display_name,
                font(10.0, Weight::Medium),
                if entry.status == EntryStatus::Verified {
                    rgb(0xC9C5BF)
                } else {
                    rgb(0xFFFFFF)
                },
                a,
            );
        };

        let legacy_unsigned = !entry.manifest.file_signed;
        let status_label = match entry.status {
            EntryStatus::Verified => "",
            EntryStatus::Missing => "Missing",
            EntryStatus::Invalid => {
                if legacy_unsigned {
                    "Unsigned"
                } else {
                    "Invalid"
                }
            }
            EntryStatus::Update => "Update",
            EntryStatus::Downgrade => "Downgrade",
        };
        let tag_font = font(8.6, Weight::SemiBold);
        let tag_w = |label: &str| -> f32 {
            painter
                .layout_no_wrap(label.to_string(), tag_font.clone(), rgb(0xFFFFFF))
                .size()
                .x
                + 12.0
        };
        let paint_tag_right =
            |right_x: f32, cy: f32, label: &str, hex: u32, text_col: Color32| -> Rect {
                let w = tag_w(label);
                let rect =
                    Rect::from_min_size(Pos2::new(right_x - w, cy - 8.0), Vec2::new(w, 16.0));
                lp.rect_filled(
                    rect,
                    egui::CornerRadius::same(5),
                    with_alpha(rgba(hex, 0.13), a),
                );
                lp.rect_stroke(
                    rect,
                    egui::CornerRadius::same(5),
                    Stroke::new(0.8_f32, with_alpha(rgba(hex, 0.38), a)),
                    egui::StrokeKind::Inside,
                );
                glass_text(
                    &lp,
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    tag_font.clone(),
                    text_col,
                    a,
                );
                rect
            };

        if let Some(p) = prog {
            if p.active {
                let label = if p.label.is_empty() {
                    "Working..."
                } else {
                    p.label.as_str()
                };
                let lw = painter
                    .layout_no_wrap(label.to_string(), font(9.5, Weight::SemiBold), honey)
                    .size()
                    .x;
                let bar_w = lw.clamp(54.0, 90.0);
                // While a file is queued/downloading the tag area shows
                // Waiting next to its real status tag (Missing / Invalid /
                // Update) instead of replacing or hiding it.
                let progress_left = right - lw.max(bar_w);
                let wait_rect =
                    paint_tag_right(progress_left - 7.0, cy, "Waiting", 0xFFB95F, honey);
                let mut action_left = wait_rect.left() - 6.0;
                if entry.status != EntryStatus::Verified {
                    let status_rect = paint_tag_right(
                        action_left,
                        cy,
                        status_label,
                        status_hex,
                        status_text_col,
                    );
                    action_left = status_rect.left() - 6.0;
                }
                paint_name_and_folder(action_left);
                glass_text(
                    &lp,
                    Pos2::new(right, cy - 2.0),
                    Align2::RIGHT_CENTER,
                    label,
                    font(9.5, Weight::SemiBold),
                    honey,
                    a,
                );
                let bar = Rect::from_min_size(
                    Pos2::new(right - bar_w, row_rect.bottom() - 5.5),
                    Vec2::new(bar_w, 2.5),
                );
                lp.rect_filled(
                    bar,
                    egui::CornerRadius::same(1),
                    with_alpha(rgba(0xFFFFFF, 0.10), a),
                );
                let fill = Rect::from_min_size(
                    bar.min,
                    Vec2::new(bar_w * p.fraction.clamp(0.0, 1.0), bar.height()),
                );
                lp.rect_filled(fill, egui::CornerRadius::same(1), with_alpha(amber, a));
                continue;
            }
        }

        if failed.is_none() && entry.status == EntryStatus::Verified {
            let label = "Verified";
            let lw = painter
                .layout_no_wrap(label.to_string(), font(9.5, Weight::SemiBold), green)
                .size()
                .x;
            let name_right = if entry.manifest.file_signed && entry.manifest.signature_ok {
                let signed_rect =
                    paint_tag_right(right - lw - 18.0, cy, "Signed", 0x7EE2A8, green);
                signed_rect.left() - 6.0
            } else {
                right - lw - 15.0
            };
            paint_name_and_folder(name_right);
            glass_text(
                &lp,
                Pos2::new(right, cy),
                Align2::RIGHT_CENTER,
                label,
                font(9.5, Weight::SemiBold),
                green,
                a,
            );
            let cx = right - lw - 9.0;
            let st = Stroke::new(1.4_f32, with_alpha(green, a));
            lp.line_segment(
                [Pos2::new(cx - 3.0, cy + 0.2), Pos2::new(cx - 0.8, cy + 2.4)],
                st,
            );
            lp.line_segment(
                [Pos2::new(cx - 0.8, cy + 2.4), Pos2::new(cx + 3.2, cy - 2.6)],
                st,
            );
            continue;
        }

        let btn_label = if failed.is_some() {
            "Retry"
        } else {
            match entry.status {
                EntryStatus::Missing => "Download",
                EntryStatus::Invalid => {
                    if legacy_unsigned {
                        "Legacy"
                    } else {
                        "Repair"
                    }
                }
                EntryStatus::Update => "Update",
                EntryStatus::Downgrade => "Downgrade",
                EntryStatus::Verified => "",
            }
        };
        let btn_accent = if failed.is_some() {
            coral
        } else {
            match entry.status {
                EntryStatus::Missing => honey,
                EntryStatus::Invalid => rgb(0xFFB0AA),
                EntryStatus::Update => honey,
                EntryStatus::Downgrade => rgb(0xB8CEFF),
                EntryStatus::Verified => white,
            }
        };
        let btn_u32: u32 = if failed.is_some() {
            0xFF6B62
        } else {
            match entry.status {
                EntryStatus::Missing => 0xFFB95F,
                EntryStatus::Invalid => 0xFF6B62,
                EntryStatus::Update => 0xFFB95F,
                EntryStatus::Downgrade => 0x8FB4FF,
                EntryStatus::Verified => 0x7EE2A8,
            }
        };
        let blw = painter
            .layout_no_wrap(btn_label.to_string(), font(9.5, Weight::SemiBold), btn_accent)
            .size()
            .x;
        let bw = (blw + 18.0).max(58.0);
        let bh = 20.0_f32;
        let btn = Rect::from_min_size(
            Pos2::new(right - bw, cy - bh * 0.5),
            Vec2::new(bw, bh),
        );
        let mut action_left = btn.left();
        if entry.status != EntryStatus::Verified {
            let tag_rect = paint_tag_right(
                action_left - 6.0,
                cy,
                status_label,
                status_hex,
                status_text_col,
            );
            action_left = tag_rect.left() - 6.0;
        }
        paint_name_and_folder(action_left);
        let actionable_status = failed.is_some()
            || entry.status != filesync::EntryStatus::Verified;
        let enabled = !offline
            && !legacy_unsigned
            && (matches!(
                state.phase,
                filesync::Phase::Ready | filesync::Phase::Syncing
            ) || (state.phase == filesync::Phase::Checking && actionable_status));
        let mut hover = false;
        let mut clicked = false;
        let btn_hit = btn.intersect(list_rect);
        if let Some(ui) = ui.as_deref_mut() {
            if btn_hit.is_positive() {
                let resp = ui.interact(btn_hit, ui.id().with(("fs-row-btn", idx)), Sense::click());
                hover = resp.hovered() && enabled;
                if hover {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() && enabled {
                    clicked = true;
                }
            }
        }
        let btn_a = if enabled { a } else { a * 0.45 };
        paint_glass(
            &lp,
            btn,
            egui::CornerRadius::same(7),
            frost(btn),
            btn_u32,
            if hover { 0.30 } else { 0.16 },
            btn_a,
            0.0,
        );
        lp.rect_stroke(
            btn,
            egui::CornerRadius::same(7),
            Stroke::new(
                0.8_f32,
                with_alpha(rgba(btn_u32, if hover { 0.75 } else { 0.42 }), btn_a),
            ),
            egui::StrokeKind::Inside,
        );
        glass_text(
            &lp,
            btn.center(),
            Align2::CENTER_CENTER,
            btn_label,
            font(9.5, Weight::SemiBold),
            btn_accent,
            btn_a,
        );
        if clicked {
            action.start_single = Some(idx);
        }
    }

    if max_scroll > 0.0 {
        let track = Rect::from_min_max(
            Pos2::new(list_rect.right() - 3.0, list_rect.top() + 2.0),
            Pos2::new(list_rect.right(), list_rect.bottom() - 2.0),
        );
        lp.rect_filled(
            track,
            egui::CornerRadius::same(1),
            with_alpha(rgba(0xFFFFFF, 0.06), a),
        );
        let view_h = list_rect.height().max(1.0);
        let thumb_h = (view_h * view_h / content_h.max(1.0)).clamp(18.0, view_h - 4.0);
        let travel = (view_h - 4.0 - thumb_h).max(0.0);
        let frac = (scroll / max_scroll).clamp(0.0, 1.0);
        let thumb = Rect::from_min_size(
            Pos2::new(track.left(), track.top() + travel * frac),
            Vec2::new(track.width(), thumb_h),
        );
        lp.rect_filled(
            thumb,
            egui::CornerRadius::same(1),
            with_alpha(rgba(0xFFFFFF, 0.28), a),
        );
    }
}

/// Compact glass CTA pill shared by the intro's Next button and the bypass
/// page's Next / Checking... button.
fn paint_cta_pill(
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    label: &str,
    hover: bool,
    enabled: bool,
) {
    let a = alpha.clamp(0.0, 1.0);
    let pill = dsa_next_rect(content).translate(offset);
    paint_glass(
        painter,
        pill,
        egui::CornerRadius::same(16),
        frost(pill),
        0x1C1C1E,
        0.46,
        a,
        1.0,
    );
    let seg = Rect::from_min_size(
        Pos2::new(pill.left() + 4.0, pill.top() + 3.0),
        Vec2::new(112.0, 26.0),
    );
    let (body, body_a) = if enabled {
        (0xFFB95F, if hover { 0.36 } else { 0.24 })
    } else {
        (0x3A3A3C, 0.42)
    };
    paint_glass(
        painter,
        seg,
        egui::CornerRadius::same(13),
        frost(seg),
        body,
        body_a,
        a,
        0.0,
    );
    let text_col = if !enabled {
        rgb(0x9A9691)
    } else if hover {
        rgb(0xFFF1DC)
    } else {
        rgb(0xFFD599)
    };
    glass_text(
        painter,
        seg.center(),
        Align2::CENTER_CENTER,
        label,
        font(11.5, Weight::SemiBold),
        text_col,
        a,
    );
}

/// Compact circular refresh glyph used in the file-sync heading pill.
fn paint_refresh_icon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
    rotation: f32,
) {
    let start = rotation + 0.55;
    let sweep = std::f32::consts::TAU * 0.78;
    let steps = 18;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let ang = start + sweep * i as f32 / steps as f32;
        pts.push(Pos2::new(
            center.x + radius * ang.cos(),
            center.y + radius * ang.sin(),
        ));
    }
    let stroke = Stroke::new(1.35_f32, color);
    painter.add(egui::Shape::line(pts, stroke));
    let ang_end = start + sweep;
    let tip = Pos2::new(
        center.x + radius * ang_end.cos(),
        center.y + radius * ang_end.sin(),
    );
    let tangent = Vec2::new(-ang_end.sin(), ang_end.cos());
    let normal = Vec2::new(ang_end.cos(), ang_end.sin());
    let back = tip - tangent * 3.7;
    painter.line_segment([tip, back + normal * 2.2], stroke);
    painter.line_segment([tip, back - normal * 2.2], stroke);
}

/// Overall Install WSA / Update action placed in the shared Next-button slot
/// outside the card, using the exact Next pill geometry and styling.
fn paint_file_sync_cta(
    ui: Option<&mut egui::Ui>,
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    state: &filesync::State,
    mode: filesync::ViewMode,
    action: &mut filesync::UiAction,
) {
    let checking = state.phase == filesync::Phase::Checking || state.phase == filesync::Phase::Idle;
    let syncing = state.phase == filesync::Phase::Syncing;
    let offline = state.online == Some(false);
    // Files that still need work and are not already downloading. Single-file
    // downloads don't lock "Download all": clicking it while one file is active
    // queues every remaining file and lets the active one continue resuming.
    let pending = state
        .entries
        .iter()
        .enumerate()
        .filter(|(i, e)| {
            e.status != filesync::EntryStatus::Verified
                && !state
                    .row_progress
                    .get(*i)
                    .is_some_and(|r| r.active)
        })
        .count();
    // Known Missing/Invalid/Update rows stay actionable even while a rescan
    // is still streaming entries, so a refresh never locks their buttons.
    let can_act = !offline && pending > 0;
    let can_recheck = !checking && !syncing && (state.entries.is_empty() || offline);
    let enabled = can_act || can_recheck;
    let label: String = if offline {
        "Retry".to_string()
    } else if pending > 0 {
        if state.downgrade_count > 0 {
            if state.update_count > 0 {
                "Apply all".to_string()
            } else {
                "Downgrade all".to_string()
            }
        } else if state.update_count > 0 {
            "Update all".to_string()
        } else {
            "Download all".to_string()
        }
    } else if checking {
        "Checking...".to_string()
    } else if state.entries.is_empty() {
        "Check Again".to_string()
    } else if syncing {
        format!("Updating {}%", (state.overall_progress * 100.0).round() as i32)
    } else if mode == filesync::ViewMode::Update {
        "Up to date".to_string()
    } else {
        "All verified".to_string()
    };

    let pill = dsa_next_rect(content).translate(offset);
    let mut hover = false;
    let mut clicked = false;
    if let Some(ui) = ui {
        let resp = ui.interact(pill, ui.id().with("fs-cta"), Sense::click());
        hover = resp.hovered() && enabled;
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        clicked = resp.clicked() && enabled;
    }
    paint_cta_pill(painter, content, offset, alpha, frost, &label, hover, enabled);
    if clicked {
        if can_act {
            action.start_all = true;
        } else if can_recheck {
            action.recheck = true;
        }
    }
}

/// Shared "Checking System" / "About DSA Next" page: left-aligned logo
/// (aligned with the card's left border), title + description to its right
/// with decorative sparkles, and a tall glass card with a heading bar and
/// empty placeholder body.
fn paint_status_page(
    mut ui: Option<&mut egui::Ui>,
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    icon: Option<egui::TextureId>,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    head_title: &str,
    body: StatusBody<'_>,
) {
    let a = alpha.clamp(0.0, 1.0);
    let t = content.top() + offset.y;
    let fs_page = matches!(&body, StatusBody::FileSync { .. });
    let half_w = if fs_page { 220.0 } else { 230.0 };
    let card_left = content.center().x - half_w + offset.x;
    let card_right = content.center().x + half_w + offset.x;

    // App mark at the left, aligned with the card's left border.
    let ir = Rect::from_min_size(Pos2::new(card_left, t + 17.0), Vec2::new(54.0, 54.0));
    let icr = egui::CornerRadius::same(14);
    if let Some(id) = icon {
        painter.add(
            egui::epaint::RectShape::filled(
                ir,
                icr,
                Color32::from_white_alpha((a * 255.0).round() as u8),
            )
            .with_texture(id, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))),
        );
    } else {
        paint_glass(painter, ir, icr, frost(ir), 0x0A84FF, 0.22, a, 0.0);
        glass_text(
            painter,
            ir.center(),
            Align2::CENTER_CENTER,
            "DSA",
            font(13.0, Weight::SemiBold),
            rgb(0xEDE6DD),
            a,
        );
    }
    grad_rect(
        painter,
        ir,
        icr,
        with_alpha(rgba(0xFFFFFF, 0.22), a),
        with_alpha(rgba(0xFFFFFF, 0.0), a),
    );
    painter.rect_stroke(
        ir,
        icr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.38), a)),
        egui::StrokeKind::Inside,
    );

    // Title + two-line description to the right of the logo.
    let tx = ir.right() + 14.0;
    let title_y = ir.top() + 14.0;
    glass_text(
        painter,
        Pos2::new(tx, title_y),
        Align2::LEFT_CENTER,
        "DSA Next",
        font(19.0, Weight::SemiBold),
        rgb(0xEDE6DD),
        a,
    );
    // Decorative sparkles filling the empty space to the right of the title.
    let title_w = painter
        .layout_no_wrap(
            "DSA Next".to_owned(),
            font(19.0, Weight::SemiBold),
            rgb(0xEDE6DD),
        )
        .size()
        .x;
    let sx0 = tx + title_w + 14.0;
    let deco = with_alpha(rgb(0xFFB95F), a);
    let deco_soft = with_alpha(rgb(0xFFE3BD), a * 0.75);
    paint_sparkle(painter, Pos2::new(sx0 + 1.0, title_y), 4.2, deco);
    paint_sparkle(painter, Pos2::new(sx0 + 15.0, title_y - 4.0), 2.6, deco_soft);
    paint_sparkle(painter, Pos2::new(sx0 + 26.0, title_y + 2.5), 1.8, deco);
    paint_sparkle(painter, Pos2::new(sx0 + 38.0, title_y - 1.5), 1.4, deco_soft);
    glass_text(
        painter,
        Pos2::new(tx, ir.top() + 35.0),
        Align2::LEFT_CENTER,
        "This installer will set up DSA Next",
        font(10.5, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );
    glass_text(
        painter,
        Pos2::new(tx, ir.top() + 49.0),
        Align2::LEFT_CENTER,
        "with Android 17 and Google Play Store included.",
        font(10.5, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );

    // Tall glass card: grown upward into the header gap and downward into
    // half of the space above the global footer.
    let card_bottom = match &body {
        StatusBody::About(_) => t + 362.0,
        _ => t + 350.0,
    };
    let card = Rect::from_min_max(
        Pos2::new(card_left, t + 85.0),
        Pos2::new(card_right, card_bottom),
    );
    let ccr = egui::CornerRadius::same(14);
    paint_glass(painter, card, ccr, frost(card), 0x18181B, 0.42, a, 1.0);

    // Heading bar spanning the full inner width of the card, with sparkles.
    let head_pill = Rect::from_min_max(
        Pos2::new(card.left() + 12.0, card.top() + 13.0),
        Pos2::new(card.right() - 12.0, card.top() + 41.0),
    );
    paint_glass(
        painter,
        head_pill,
        egui::CornerRadius::same(12),
        frost(head_pill),
        0x1C1C1E,
        0.46,
        a,
        0.0,
    );
    glass_text(
        painter,
        head_pill.center(),
        Align2::CENTER_CENTER,
        head_title,
        font(11.5, Weight::SemiBold),
        rgb(0xFFFFFF),
        a,
    );
    let tw = painter
        .layout_no_wrap(
            head_title.to_owned(),
            font(11.5, Weight::SemiBold),
            rgb(0xFFFFFF),
        )
        .size()
        .x;
    let star_col = with_alpha(rgb(0xFFB95F), a);
    let hc = head_pill.center();
    for side in [-1.0_f32, 1.0_f32] {
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (tw * 0.5 + 19.0), hc.y),
            4.6,
            star_col,
        );
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (tw * 0.5 + 36.0), hc.y - 3.5),
            2.5,
            star_col,
        );
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (tw * 0.5 + 49.0), hc.y + 4.0),
            1.7,
            star_col,
        );
    }

    // Body card: empty placeholder on Install WSA; on About it holds a short
    // description plus a segmented pill of external links.
    let body_card = Rect::from_min_max(
        Pos2::new(card.left() + 12.0, card.top() + 47.0),
        Pos2::new(card.right() - 12.0, card.bottom() - 8.0),
    );
    paint_glass(
        painter,
        body_card,
        egui::CornerRadius::same(10),
        frost(body_card),
        0x1C1C1E,
        0.34,
        a,
        0.0,
    );
    match body {
        StatusBody::About(link_icons) => {
        const ABOUT_DESC: &str = "DSA Next is a free, source-available Android 17 (LineageOS) experience that runs alongside Windows 10 and 11 on the same device, feeling native on a PC while adapting to tablet and phone-sized window modes. It brings Google Play Store, root access, key mapping, and WebDAV drive mounting together with system repair and management tools, and is built to grow with deeper Windows integration and more capabilities over time, by AT Tech Zone (MR CYBER).";
        let wrap_w = body_card.width() - 28.0;
        let g = painter.layout(
            ABOUT_DESC.to_owned(),
            font(11.5, Weight::Regular),
            with_alpha(rgb(0xFFFFFF), a),
            wrap_w,
        );
        let pad = 4.0_f32;
        let pill_h = 46.0_f32;
        let top = body_card.top() + 16.0;
        let pill_top = body_card.bottom() - 14.0 - pill_h;
        let dpos = Pos2::new(body_card.left() + 16.0, top);
        painter.galley_with_override_text_color(
            dpos + Vec2::new(0.0, 1.0),
            g.clone(),
            with_alpha(rgba(0x000000, 0.55), a),
        );
        painter.galley_with_override_text_color(
            dpos,
            g,
            with_alpha(rgb(0xFFFFFF), a),
        );

        // Segmented link pill (same visual language as the bottom tab pill).
        let pill = Rect::from_min_size(
            Pos2::new(body_card.left() + 12.0, pill_top),
            Vec2::new(body_card.width() - 24.0, pill_h),
        );
        paint_glass(
            painter,
            pill,
            egui::CornerRadius::same(15),
            frost(pill),
            0x1C1C1E,
            0.46,
            a,
            0.0,
        );
        let links: [(&str, &str, u32); 4] = [
            ("YouTube", "https://www.youtube.com/@AT_Tech_Zone", 0xFF3B30),
            ("GitHub", "https://github.com/DSA-Next/dsa-next", 0xE8E8EA),
            ("Get a Coffee", "https://buymeacoffee.com/mrcyberdev", 0xFFB95F),
            (
                "Website",
                "https://wsa-installer-website.vercel.app/",
                0x0A84FF,
            ),
        ];
        let seg_w = (pill.width() - pad * 2.0) / 4.0;
        let seg_h = pill.height() - pad * 2.0;
        let mut hovered = [false; 4];
        let mut clicked: Option<usize> = None;
        if let Some(ui) = ui.as_deref_mut() {
            for i in 0..4 {
                let seg = Rect::from_min_size(
                    Pos2::new(pill.left() + pad + seg_w * i as f32, pill.top() + pad),
                    Vec2::new(seg_w, seg_h),
                );
                let resp = ui.interact(
                    seg,
                    ui.id().with(("about-link", i)),
                    Sense::click(),
                );
                hovered[i] = resp.hovered();
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        }
        for (i, (label, _url, accent)) in links.iter().enumerate() {
            let seg = Rect::from_min_size(
                Pos2::new(pill.left() + pad + seg_w * i as f32, pill.top() + pad),
                Vec2::new(seg_w, seg_h),
            );
            if hovered[i] {
                paint_glass(
                    painter,
                    seg,
                    egui::CornerRadius::same(11),
                    frost(seg),
                    *accent,
                    0.26,
                    a,
                    0.0,
                );
            }
            let icon_r = 7.0_f32;
            let tw = painter
                .layout_no_wrap(
                    (*label).to_owned(),
                    font(10.0, Weight::SemiBold),
                    with_alpha(rgb(0xFFFFFF), a),
                )
                .size()
                .x;
            let gap_i = 5.0_f32;
            let total = icon_r * 2.0 + gap_i + tw;
            let ic = Pos2::new(seg.center().x - total * 0.5 + icon_r, seg.center().y);
            let accent_col = with_alpha(rgb(*accent), a);
            if i == 3 {
                paint_icon_globe(
                    painter,
                    ic,
                    icon_r,
                    with_alpha(rgb(0xDCEBFF), a),
                );
            } else if let Some(tex) = link_icons[i] {
                let dst = if i == 1 {
                    // Black GitHub mark sits on a light macOS-style tile.
                    let tile = Rect::from_center_size(ic, Vec2::splat(icon_r * 2.0 + 2.0));
                    paint_app_tile(
                        painter,
                        tile,
                        egui::CornerRadius::same(4),
                        0xFFFFFF,
                        0xE6E6EA,
                        a,
                    );
                    Rect::from_center_size(ic, Vec2::splat(icon_r * 2.0 - 1.0))
                } else {
                    Rect::from_center_size(ic, Vec2::splat(icon_r * 2.0 + 1.0))
                };
                painter.image(
                    tex,
                    dst,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha((a * 255.0).round() as u8),
                );
            } else {
                match i {
                    0 => paint_icon_youtube(painter, ic, icon_r, accent_col),
                    1 => paint_icon_github(painter, ic, icon_r, accent_col),
                    2 => paint_icon_coffee(painter, ic, icon_r, accent_col),
                    _ => paint_icon_star(painter, ic, icon_r, accent_col),
                }
            }
            glass_text(
                painter,
                Pos2::new(ic.x + icon_r + gap_i, seg.center().y),
                Align2::LEFT_CENTER,
                label,
                font(10.0, Weight::SemiBold),
                rgb(0xFFFFFF),
                a,
            );
        }
        if let Some(i) = clicked {
            wsa_settings::open_url(links[i].1);
        }
        }
        StatusBody::SystemScan {
            result,
            progress,
            checking,
            time,
        } => {
            let green = rgb(0x7EE2A8);
            let amber = rgb(0xFFB95F);
            let muted = rgb(0x9A9691);
            let honey = rgb(0xFFD599);
            let coral = rgb(0xFF6B62);
            let state_rows = progress
                .map(|p| p.rows)
                .or_else(|| result.map(|r| r.rows));
            if let Some(rows) = state_rows {
                let mut items: Vec<(&str, &str, Color32, bool)> = Vec::with_capacity(7);
                for (i, row) in rows.iter().enumerate() {
                    let label = syscheck::SCAN_ROWS[i];
                    let (value, col, busy) = match row.status {
                        syscheck::ScanStatus::Pending => ("Pending", muted, false),
                        syscheck::ScanStatus::Checking => (
                            if row.detail.is_empty() {
                                "Checking..."
                            } else {
                                row.detail
                            },
                            honey,
                            true,
                        ),
                        syscheck::ScanStatus::Ready => {
                            (if row.detail.is_empty() { "Ready" } else { row.detail }, green, false)
                        }
                        syscheck::ScanStatus::PendingRestart => (
                            if row.detail.is_empty() {
                                "Restart pending"
                            } else {
                                row.detail
                            },
                            amber,
                            false,
                        ),
                        syscheck::ScanStatus::Disabled => {
                            (if row.detail.is_empty() { "Disabled" } else { row.detail }, coral, false)
                        }
                        syscheck::ScanStatus::Warning => {
                            (if row.detail.is_empty() { "Unknown" } else { row.detail }, amber, false)
                        }
                        syscheck::ScanStatus::Failed => {
                            (if row.detail.is_empty() { "Failed" } else { row.detail }, coral, false)
                        }
                    };
                    items.push((label, value, col, busy));
                }
                paint_status_rows(painter, body_card, a, time, &items);
            } else {
                let busy = checking;
                let v = if busy { "Checking..." } else { "Pending" };
                let c = if busy { honey } else { muted };
                let items: Vec<(&str, &str, Color32, bool)> = syscheck::SCAN_ROWS
                    .iter()
                    .map(|label| (*label, v, c, busy))
                    .collect();
                paint_status_rows(painter, body_card, a, time, &items);
            }
        }
        StatusBody::SetupPc {
            result,
            progress,
            checking,
            time,
        } => {
            let green = rgb(0x7EE2A8);
            let amber = rgb(0xFFB95F);
            let muted = rgb(0x9A9691);
            let honey = rgb(0xFFD599);
            let state_rows = progress
                .map(|p| p.rows)
                .or_else(|| result.map(|r| r.rows));
            let restart_needed = progress
                .map(|p| p.restart_needed)
                .or_else(|| result.map(|r| r.restart_needed))
                .unwrap_or(false);
            if let Some(rows) = state_rows {
                let mut items: Vec<(&str, &str, Color32, bool)> = Vec::with_capacity(6);
                for (i, row) in rows.iter().enumerate() {
                    let label = syscheck::ROWS[i];
                    let (value, col, busy) = match row.phase {
                        syscheck::RowPhase::Pending => ("Pending", muted, false),
                        syscheck::RowPhase::Checking => ("Checking...", honey, true),
                        syscheck::RowPhase::Done => {
                            let tone = if restart_needed && (i == 0 || i == 2) {
                                amber
                            } else {
                                green
                            };
                            (row.detail, tone, false)
                        }
                    };
                    items.push((label, value, col, busy));
                }
                paint_status_rows(painter, body_card, a, time, &items);
            } else {
                let busy = checking;
                let v = if busy { "Checking..." } else { "Pending" };
                let c = if busy { honey } else { muted };
                let items: Vec<(&str, &str, Color32, bool)> = syscheck::ROWS
                    .iter()
                    .map(|label| (*label, v, c, busy))
                    .collect();
                paint_status_rows(painter, body_card, a, time, &items);
            }
        }
        StatusBody::FileSync {
            state,
            mode,
            action,
            time,
        } => {
            // Compact Online/Offline status pill on the left of the heading
            // title; the refresh icon on the right clears the list, fetches a
            // fresh manifest JSON from GitHub and runs a full fresh check.
            let offline = state.online == Some(false);
            let status_text = if offline { "Offline" } else { "Online" };
            let status_col = if offline {
                rgb(0xFF6B62)
            } else {
                rgb(0x7EE2A8)
            };
            let status_font = font(9.5, Weight::SemiBold);
            let status_tw = painter
                .layout_no_wrap(status_text.to_string(), status_font.clone(), status_col)
                .size()
                .x;
            let online_pill = Rect::from_min_size(
                Pos2::new(head_pill.left() + 6.0, head_pill.center().y - 10.0),
                Vec2::new((status_tw + 27.0).max(50.0), 20.0),
            );
            paint_glass(
                painter,
                online_pill,
                egui::CornerRadius::same(10),
                frost(online_pill),
                0x1C1C1E,
                0.46,
                a,
                0.0,
            );
            let dot_pos = Pos2::new(online_pill.left() + 11.5, online_pill.center().y);
            painter.circle_filled(dot_pos, 2.3, with_alpha(status_col, a));
            glass_text(
                painter,
                Pos2::new(dot_pos.x + 6.5, online_pill.center().y),
                Align2::LEFT_CENTER,
                status_text,
                status_font,
                status_col,
                a,
            );
            let refresh_enabled = !state.refreshing;
            let refresh_btn = Rect::from_min_size(
                Pos2::new(
                    head_pill.right() - 6.0 - 28.0,
                    head_pill.center().y - 10.0,
                ),
                Vec2::new(28.0, 20.0),
            );
            let mut refresh_hover = false;
            let mut refresh_clicked = false;
            if let Some(ui) = ui.as_deref_mut() {
                let resp = ui.interact(
                    refresh_btn,
                    ui.id().with("fs-refresh"),
                    Sense::click(),
                );
                refresh_hover = resp.hovered() && refresh_enabled;
                if refresh_hover {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                refresh_clicked = resp.clicked() && refresh_enabled;
            }
            paint_glass(
                painter,
                refresh_btn,
                egui::CornerRadius::same(10),
                frost(refresh_btn),
                0x1C1C1E,
                if refresh_hover { 0.62 } else { 0.46 },
                a,
                0.0,
            );
            let r_col = if state.phase == filesync::Phase::Checking || state.refreshing {
                rgb(0xFFD599)
            } else if state.online == Some(false) {
                rgb(0xFF6B62)
            } else if refresh_hover {
                rgb(0xFFD599)
            } else {
                rgb(0xEDE6DD)
            };
            let rotation = if state.refreshing { time * 4.5 } else { 0.0 };
            paint_refresh_icon(
                painter,
                refresh_btn.center(),
                5.1,
                with_alpha(r_col, a),
                rotation,
            );
            if refresh_clicked {
                action.refresh = true;
            }
            paint_file_sync_body(
                ui.as_deref_mut(),
                painter,
                body_card,
                frost,
                a,
                time,
                state,
                mode,
                action,
            );
        }
    }
}

/// Step 0 of the DSA Next flow — the intro page. The wording is app.py's
/// `page_intro`; the visuals are this app's own classic style.
fn paint_wsa_intro(
    mut ui: Option<&mut egui::Ui>,
    painter: &egui::Painter,
    content: Rect,
    offset: Vec2,
    alpha: f32,
    step: u8,
    acc: Color32,
    icon: Option<egui::TextureId>,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
    cta_hover: bool,
    scan_result: Option<&syscheck::ScanResult>,
    scan_progress: Option<&syscheck::ScanProgress>,
    scan_checking: bool,
    bypass_result: Option<&syscheck::CheckResult>,
    bypass_progress: Option<&syscheck::CheckProgress>,
    bypass_checking: bool,
    sys_time: f32,
    fs_state: &filesync::State,
    fs_action: &mut filesync::UiAction,
) {
    if step > 0 {
        if step == 1 {
            paint_status_page(
                None,
                painter,
                content,
                offset,
                alpha,
                icon,
                frost,
                "System Check",
                StatusBody::SystemScan {
                    result: scan_result,
                    progress: scan_progress,
                    checking: scan_checking,
                    time: sys_time,
                },
            );
            let (label, enabled) = if scan_checking || scan_result.is_none() {
                ("Checking...", false)
            } else if let Some(res) = scan_result {
                if res.bios_disabled || res.missing_features {
                    ("Enable", true)
                } else {
                    ("Next", true)
                }
            } else {
                ("Checking...", false)
            };
            paint_cta_pill(
                painter,
                content,
                offset,
                alpha,
                frost,
                label,
                enabled && cta_hover,
                enabled,
            );
        } else if step == 2 {
            paint_status_page(
                None,
                painter,
                content,
                offset,
                alpha,
                icon,
                frost,
                "Setup Your PC",
                StatusBody::SetupPc {
                    result: bypass_result,
                    progress: bypass_progress,
                    checking: bypass_checking,
                    time: sys_time,
                },
            );
            let (label, enabled) = if bypass_checking || bypass_result.is_none() {
                ("Checking...", false)
            } else {
                ("Next", true)
            };
            paint_cta_pill(
                painter,
                content,
                offset,
                alpha,
                frost,
                label,
                enabled && cta_hover,
                enabled,
            );
        } else {
            paint_status_page(
                ui.as_deref_mut(),
                painter,
                content,
                offset,
                alpha,
                icon,
                frost,
                "Install DSA Next",
                StatusBody::FileSync {
                    state: fs_state,
                    mode: filesync::ViewMode::Install,
                    action: fs_action,
                    time: sys_time,
                },
            );
        }
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let cx = content.center().x + offset.x;
    let t = content.top() + offset.y;

    // App mark: original WSA Installer artwork straight on the backdrop
    // (no card/tile under it), with a light glassic sheen + rim.
    // The whole intro stack sits 40 px lower so breathing room is above the
    // icon (was empty below the card) while the Next button stays anchored.
    let ir = Rect::from_center_size(Pos2::new(cx, t + 76.0), Vec2::new(66.0, 66.0));
    let icr = egui::CornerRadius::same(16);
    if let Some(id) = icon {
        painter.add(
            egui::epaint::RectShape::filled(ir, icr, Color32::from_white_alpha((a * 255.0).round() as u8))
                .with_texture(id, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))),
        );
    } else {
        paint_glass(painter, ir, icr, frost(ir), 0x0A84FF, 0.22, a, 0.0);
        glass_text(
            painter,
            ir.center(),
            Align2::CENTER_CENTER,
            "DSA",
            font(16.0, Weight::SemiBold),
            rgb(0xEDE6DD),
            a,
        );
    }
    grad_rect(
        painter,
        ir,
        icr,
        with_alpha(rgba(0xFFFFFF, 0.22), a),
        with_alpha(rgba(0xFFFFFF, 0.0), a),
    );
    painter.rect_stroke(
        ir,
        icr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.38), a)),
        egui::StrokeKind::Inside,
    );

    // Centered title + two-line subtitle for the intro step.
    glass_text(
        painter,
        Pos2::new(cx, t + 130.0),
        Align2::CENTER_CENTER,
        "DSA Next",
        font(23.0, Weight::SemiBold),
        rgb(0xEDE6DD),
        a,
    );
    glass_text(
        painter,
        Pos2::new(cx, t + 151.0),
        Align2::CENTER_CENTER,
        "This installer will set up DSA Next",
        font(12.0, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );
    glass_text(
        painter,
        Pos2::new(cx, t + 167.0),
        Align2::CENTER_CENTER,
        "with Android 17 and Google Play Store included.",
        font(12.0, Weight::Regular),
        rgb(0xFFFFFF),
        a,
    );

    // Requirements card — same five checks as app.py, with Windows 10 and
    // Windows 11 both listed.
    let card = wsa_card_rect(content, offset);
    let ccr = egui::CornerRadius::same(14);
    paint_glass(painter, card, ccr, frost(card), 0x18181B, 0.42, a, 1.0);
    // Header bar (Minimum Requirements on the intro / Checking System on
    // step 2) spanning the full inner width of the card, flanked by sparkles.
    let head_title = "Minimum Requirements";
    let head_pill = Rect::from_min_max(
        Pos2::new(card.left() + 12.0, card.top() + 13.0),
        Pos2::new(card.right() - 12.0, card.top() + 41.0),
    );
    paint_glass(
        painter,
        head_pill,
        egui::CornerRadius::same(12),
        frost(head_pill),
        0x1C1C1E,
        0.46,
        a,
        0.0,
    );
    glass_text(
        painter,
        head_pill.center(),
        Align2::CENTER_CENTER,
        head_title,
        font(11.5, Weight::SemiBold),
        rgb(0xFFFFFF),
        a,
    );
    let tw = painter
        .layout_no_wrap(
            head_title.to_owned(),
            font(11.5, Weight::SemiBold),
            rgb(0xFFFFFF),
        )
        .size()
        .x;
    let star_col = with_alpha(rgb(0xFFB95F), a);
    let hc = head_pill.center();
    for side in [-1.0_f32, 1.0_f32] {
        paint_sparkle(painter, Pos2::new(hc.x + side * (tw * 0.5 + 19.0), hc.y), 4.6, star_col);
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (tw * 0.5 + 36.0), hc.y - 3.5),
            2.5,
            star_col,
        );
        paint_sparkle(
            painter,
            Pos2::new(hc.x + side * (tw * 0.5 + 49.0), hc.y + 4.0),
            1.7,
            star_col,
        );
    }

    // Second glass card holding the requirement checklist (ticks + white text).
    let req_card = Rect::from_min_max(
        Pos2::new(card.left() + 12.0, card.top() + 47.0),
        Pos2::new(card.right() - 12.0, card.bottom() - 8.0),
    );
    paint_glass(
        painter,
        req_card,
        egui::CornerRadius::same(10),
        frost(req_card),
        0x1C1C1E,
        0.34,
        a,
        0.0,
    );
    if step == 0 {
        let reqs = [
            "Windows 10 or Windows 11",
            "Minimum 8 GB RAM",
            "10 GB free disk space",
            "Active internet connection",
            "Administrator privileges",
        ];
        for (i, r) in reqs.iter().enumerate() {
            let cy = req_card.top() + 18.0 + i as f32 * 19.6;
            let ic = Pos2::new(req_card.left() + 20.0, cy);
            painter.circle_stroke(ic, 5.8, Stroke::new(1.2_f32, with_alpha(acc, a)));
            painter.line_segment(
                [ic + Vec2::new(-2.7, 0.4), ic + Vec2::new(-0.8, 2.4)],
                Stroke::new(1.5_f32, with_alpha(acc, a)),
            );
            painter.line_segment(
                [ic + Vec2::new(-0.8, 2.4), ic + Vec2::new(3.1, -2.5)],
                Stroke::new(1.5_f32, with_alpha(acc, a)),
            );
            glass_text(
                painter,
                Pos2::new(req_card.left() + 38.0, cy),
                Align2::LEFT_CENTER,
                r,
                font(11.5, Weight::Medium),
                rgb(0xFFFFFF),
                a,
            );
        }
    }

    if step == 0 {
        paint_cta_pill(painter, content, offset, alpha, frost, "Next", cta_hover, true);
    }
}

// ---------------------------------------------------------------------------
// Modal Liquid-Glass dialogs (Restart Required / Enable Virtualization)
// ---------------------------------------------------------------------------

fn dialog_button(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    id: &'static str,
    label: &str,
    primary: bool,
    accent: u32,
    enabled: bool,
    alpha: f32,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
) -> bool {
    let resp = if enabled {
        Some(ui.interact(rect, ui.id().with(id), Sense::click()))
    } else {
        None
    };
    let hover = resp.as_ref().is_some_and(|r| r.hovered());
    if enabled && hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let a = alpha.clamp(0.0, 1.0) * if enabled { 1.0 } else { 0.45 };
    let cr = egui::CornerRadius::same(9);
    if primary {
        paint_glass(
            painter,
            rect,
            cr,
            frost(rect),
            accent,
            if hover { 0.98 } else { 0.88 },
            a,
            0.0,
        );
        let txt_col = if accent == 0xFFB95F || accent == 0xFFD599 {
            rgb(0x1C1C1E)
        } else {
            rgb(0xFFFFFF)
        };
        glass_text(
            painter,
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font(10.3, Weight::SemiBold),
            txt_col,
            a,
        );
    } else {
        paint_glass(
            painter,
            rect,
            cr,
            frost(rect),
            0x2A2A2E,
            if hover { 0.82 } else { 0.56 },
            a,
            0.0,
        );
        glass_text(
            painter,
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font(10.3, Weight::Medium),
            if hover { rgb(0xFFFFFF) } else { rgb(0xE6E2DC) },
            a,
        );
    }
    resp.is_some_and(|r| r.clicked())
}

/// Paint the modal backdrop + centered 22 px Tahoe glass dialog and handle
/// its button clicks. Input to the underlying page is gated by `dialog_open`.
fn paint_wsa_dialog(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    win_rect: Rect,
    win_cr: egui::CornerRadius,
    dialog: DialogKind,
    t: f32,
    restart_countdown: Option<f32>,
    restart_fired: bool,
    frost: &dyn Fn(Rect) -> Option<(egui::TextureId, Rect)>,
) -> DialogAction {
    if dialog == DialogKind::None {
        return DialogAction::None;
    }
    let e = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    let a = e.clamp(0.0, 1.0);
    let dp = painter.with_clip_rect(win_rect);

    // Modal dark frosted backdrop over the whole app window.
    paint_glass(
        &dp,
        win_rect,
        win_cr,
        frost(win_rect),
        0x050506,
        0.78,
        a,
        0.0,
    );
    dp.rect_filled(win_rect, win_cr, with_alpha(rgba(0x000000, 0.42), a));

    // Full-window blocker above the page widgets, below the dialog buttons.
    let _ = ui.interact(win_rect, ui.id().with("wsa-dialog-backdrop"), Sense::click_and_drag());

    let card_base = Rect::from_center_size(
        win_rect.center(),
        match dialog {
            DialogKind::RestartRequired => Vec2::new(372.0, 278.0),
            _ => Vec2::new(372.0, 252.0),
        },
    );
    let scale = 0.94 + 0.06 * e;
    let off = Vec2::new(0.0, 10.0 * (1.0 - e));
    let map_rect = |r: Rect| -> Rect {
        let c = win_rect.center();
        Rect::from_min_max(c + (r.min - c) * scale + off, c + (r.max - c) * scale + off)
    };
    let card = map_rect(card_base);

    // Layered floating drop shadow.
    for (spread, dy, sa) in [(13.0, 9.0, 0.16), (7.0, 5.0, 0.20), (2.5, 2.5, 0.26)] {
        dp.rect_filled(
            card.expand(spread).translate(Vec2::new(0.0, dy)),
            egui::CornerRadius::same((18.0 + spread * 0.45) as u8),
            with_alpha(rgba(0x000000, sa), a),
        );
    }
    let card_cr = egui::CornerRadius::same(18);
    paint_glass(&dp, card, card_cr, frost(card), 0x1A1816, 0.62, a, 1.0);
    dp.rect_stroke(
        card,
        card_cr,
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.16), a)),
        egui::StrokeKind::Inside,
    );

    let is_restart = dialog == DialogKind::RestartRequired;
    let accent_col: u32 = if is_restart { 0xFFB95F } else { 0xFF6B62 };
    let badge_c = Pos2::new(card.center().x, card.top() + 40.0);
    let badge = Rect::from_center_size(badge_c, Vec2::new(38.0, 38.0));
    paint_glass(
        &dp,
        badge,
        egui::CornerRadius::same(12),
        frost(badge),
        accent_col,
        0.30,
        a,
        0.0,
    );
    dp.rect_stroke(
        badge,
        egui::CornerRadius::same(12),
        Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.28), a)),
        egui::StrokeKind::Inside,
    );
    let icon_stroke = Stroke::new(1.5_f32, with_alpha(rgb(0xFFE3BD), a));
    if is_restart {
        let r = 6.4_f32;
        let start = -PI * 0.35;
        let end = PI * 1.25;
        let mut pts = Vec::new();
        for i in 0..=28 {
            let ang = start + (end - start) * i as f32 / 28.0;
            pts.push(badge_c + Vec2::new(ang.cos() * r, ang.sin() * r));
        }
        dp.add(egui::Shape::line(pts, icon_stroke));
        let p_end = badge_c + Vec2::new(end.cos() * r, end.sin() * r);
        let tan = Vec2::new(-end.sin(), end.cos());
        let rad = Vec2::new(end.cos(), end.sin());
        dp.line_segment([p_end, p_end - tan * 3.9 + rad * 2.7], icon_stroke);
        dp.line_segment([p_end, p_end - tan * 3.9 - rad * 2.7], icon_stroke);
    } else {
        let s = 6.0_f32;
        let chip = Rect::from_center_size(badge_c, Vec2::splat(s * 2.0));
        dp.rect_stroke(
            chip,
            egui::CornerRadius::same(2),
            Stroke::new(1.3_f32, with_alpha(rgb(0xFFE3BD), a)),
            egui::StrokeKind::Inside,
        );
        dp.rect_stroke(
            Rect::from_center_size(badge_c, Vec2::splat(s)),
            egui::CornerRadius::same(1),
            Stroke::new(1.0_f32, with_alpha(rgb(0xFFE3BD), a)),
            egui::StrokeKind::Inside,
        );
        for k in [-0.5_f32, 0.0, 0.5] {
            let o = s * 2.0 * k;
            let pin_st = Stroke::new(1.15_f32, with_alpha(rgb(0xFFE3BD), a));
            dp.line_segment(
                [
                    Pos2::new(badge_c.x + o, chip.top() - 2.7),
                    Pos2::new(badge_c.x + o, chip.top()),
                ],
                pin_st,
            );
            dp.line_segment(
                [
                    Pos2::new(badge_c.x + o, chip.bottom()),
                    Pos2::new(badge_c.x + o, chip.bottom() + 2.7),
                ],
                pin_st,
            );
            dp.line_segment(
                [
                    Pos2::new(chip.left() - 2.7, badge_c.y + o),
                    Pos2::new(chip.left(), badge_c.y + o),
                ],
                pin_st,
            );
            dp.line_segment(
                [
                    Pos2::new(chip.right(), badge_c.y + o),
                    Pos2::new(chip.right() + 2.7, badge_c.y + o),
                ],
                pin_st,
            );
        }
    }

    let title = if is_restart {
        "Restart Required"
    } else {
        "Enable Virtualization in BIOS"
    };
    glass_text(
        &dp,
        Pos2::new(card.center().x, card.top() + 79.0),
        Align2::CENTER_CENTER,
        title,
        font(15.5, Weight::SemiBold),
        rgb(0xF5F2EE),
        a,
    );

    if is_restart {
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 103.0),
            Align2::CENTER_CENTER,
            "Windows features have been enabled successfully.",
            font(10.5, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 118.0),
            Align2::CENTER_CENTER,
            "A system restart is required to apply these changes.",
            font(10.5, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        let info = Rect::from_min_max(
            Pos2::new(card.left() + 22.0, card.top() + 134.0),
            Pos2::new(card.right() - 22.0, card.top() + 170.0),
        );
        dp.rect_filled(
            info,
            egui::CornerRadius::same(9),
            with_alpha(rgba(0x1C1C1E, 0.62), a),
        );
        dp.rect_stroke(
            info,
            egui::CornerRadius::same(9),
            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.14), a)),
            egui::StrokeKind::Inside,
        );
        glass_text(
            &dp,
            info.center(),
            Align2::CENTER_CENTER,
            "The installer will automatically resume after restart.",
            font(9.5, Weight::Medium),
            rgb(0xC9C5BF),
            a,
        );
        if let Some(rem) = restart_countdown {
            let msg = if restart_fired {
                "Restarting...".to_string()
            } else {
                format!("Restarting in {}s...", rem.ceil().max(1.0) as i32)
            };
            glass_text(
                &dp,
                Pos2::new(card.center().x, card.top() + 196.0),
                Align2::CENTER_CENTER,
                &msg,
                font(10.5, Weight::SemiBold),
                rgb(0xFF6B62),
                a,
            );
        }
        let btn_top = card.bottom() - 45.0;
        let btn_h = 28.0_f32;
        let now_r = Rect::from_min_size(
            Pos2::new(card.right() - 18.0 - 98.0, btn_top),
            Vec2::new(98.0, btn_h),
        );
        let later_r = Rect::from_min_size(
            Pos2::new(now_r.left() - 8.0 - 96.0, btn_top),
            Vec2::new(96.0, btn_h),
        );
        let enabled = restart_countdown.is_none() && !restart_fired;
        let mut action = DialogAction::None;
        if dialog_button(
            ui,
            &dp,
            later_r,
            "dialog-restart-later",
            "Restart Later",
            false,
            0xFFB95F,
            enabled,
            a,
            frost,
        ) {
            action = DialogAction::RestartLater;
        }
        if dialog_button(
            ui,
            &dp,
            now_r,
            "dialog-restart-now",
            "Restart Now",
            true,
            0xFF453A,
            enabled,
            a,
            frost,
        ) {
            action = DialogAction::RestartNow;
        }
        action
    } else {
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 102.0),
            Align2::CENTER_CENTER,
            "Hardware virtualization (VT-x/AMD-V) is disabled.",
            font(10.5, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 117.0),
            Align2::CENTER_CENTER,
            "Restart your PC, enter BIOS/UEFI setup according to",
            font(10.0, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 131.0),
            Align2::CENTER_CENTER,
            "your laptop model (F2 / Del / F10 / Esc), enable",
            font(10.0, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        glass_text(
            &dp,
            Pos2::new(card.center().x, card.top() + 145.0),
            Align2::CENTER_CENTER,
            "Intel VT-x / AMD-V, save and exit.",
            font(10.0, Weight::Regular),
            rgb(0xEDE6DD),
            a,
        );
        let close_r = Rect::from_min_size(
            Pos2::new(card.right() - 18.0 - 86.0, card.bottom() - 45.0),
            Vec2::new(86.0, 28.0),
        );
        if dialog_button(
            ui,
            &dp,
            close_r,
            "dialog-bios-close",
            "Close",
            true,
            0xFFB95F,
            true,
            a,
            frost,
        ) {
            DialogAction::BiosClose
        } else {
            DialogAction::None
        }
    }
}

// ---------------------------------------------------------------------------
// Live wallpaper discovery + playback
// ---------------------------------------------------------------------------

/// Videos usable as a live wallpaper, newest first. Folders are probed at
/// startup and again every time the Control Center opens, so files dropped
/// into `assets\wallpaper` show up without a rebuild.
fn scan_wallpapers() -> Vec<PathBuf> {
    const EXTS: [&str; 6] = ["mp4", "mov", "m4v", "webm", "mkv", "avi"];
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.join("assets").join("wallpaper"));
            roots.push(dir.join("wallpaper"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("assets").join("wallpaper"));
        roots.push(cwd.join("wallpaper"));
    }

    let mut out: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase());
            if !ext.is_some_and(|e| EXTS.contains(&e.as_str())) {
                continue;
            }
            if !out.iter().any(|p| p == &path) {
                out.push(path);
            }
        }
    }
    out.sort_by_key(|p| {
        std::cmp::Reverse(
            fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH),
        )
    });
    out
}

/// Resolve a persisted wallpaper filename to an index in the scanned clip
/// list. Empty / missing names fall back to `lanterns-dusk.mp4`, then to the
/// first clip (matching WSA client.exe's default boot clip).
fn wallpaper_index_for_name(wallpapers: &[PathBuf], wanted: &str) -> Option<usize> {
    let find = |name: &str| {
        wallpapers.iter().position(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
    };
    let trimmed = wanted.trim();
    if !trimmed.is_empty() {
        if let Some(idx) = find(trimmed) {
            return Some(idx);
        }
    }
    find("lanterns-dusk.mp4").or_else(|| (!wallpapers.is_empty()).then_some(0))
}

/// Live wallpaper playback: a Media Foundation decoder thread publishes RGBA
/// frames into a shared slot; the UI uploads them into one texture.
struct LiveWallpaper {
    path: Option<PathBuf>,
    target: (u32, u32),
    slot: Arc<Mutex<mfw::FrameSlot>>,
    stop: Arc<AtomicBool>,
    /// Live Speed / Intensity values handed to the decoder (f32 bits).
    speed_ctl: Arc<AtomicU32>,
    int_ctl: Arc<AtomicU32>,
    /// Current clip generation; bumped on every switch so a detached old
    /// decoder can never publish a frame over the new clip.
    gen: u64,
    handle: Option<thread::JoinHandle<()>>,
    tex: Option<TextureHandle>,
    /// 1/8-resolution frost copy used by Control Center glass tiles.
    blur_tex: Option<TextureHandle>,
    blur_tick: u32,
    last_seq: u64,
    frame: (u32, u32),
    /// Frame counter right after the current clip spawned; used to know when
    /// a fresh frame has arrived (for the "Wallpaper as Picture" freeze).
    spawn_seq: u64,
    /// Still preview picture (PNG next to the clip) loaded in picture mode.
    pic_path: Option<PathBuf>,
    /// Original decoded RGBA of the picture preview (kept so Intensity can
    /// reshape it live without re-reading the PNG).
    pic_orig: Option<(u32, u32, Vec<u8>)>,
    /// Intensity last applied to the picture pixels.
    pic_inten: f32,
}

impl LiveWallpaper {
    fn new() -> Self {
        Self {
            path: None,
            target: (0, 0),
            slot: Arc::new(Mutex::new(mfw::FrameSlot::new())),
            stop: Arc::new(AtomicBool::new(false)),
            speed_ctl: Arc::new(AtomicU32::new(1.0f32.to_bits())),
            int_ctl: Arc::new(AtomicU32::new(1.0f32.to_bits())),
            gen: 0,
            handle: None,
            tex: None,
            blur_tex: None,
            // Start at 3 so the very first uploaded frame also builds the
            // frost snapshot (glass is ready on the first painted frame).
            blur_tick: 3,
            last_seq: 0,
            frame: (0, 0),
            spawn_seq: 0,
            pic_path: None,
            pic_orig: None,
            pic_inten: 1.0,
        }
    }

    /// Start (or restart) playback whenever the selection or decode box changes.
    fn set_path(&mut self, path: Option<PathBuf>, target: (u32, u32)) {
        // Retry when a previous spawn failed (no handle) even if the path
        // looks unchanged — that used to leave playback permanently dead.
        let retry = path.is_some() && self.handle.is_none();
        // Picture mode leaves `path == None` while a PNG texture is still on
        // screen. Switching to a manual backdrop theme must clear that stale
        // picture instead of hitting the unchanged-path early return.
        let stale_picture = path.is_none() && (self.tex.is_some() || self.blur_tex.is_some());
        if self.path == path && self.target == target && !retry && !stale_picture {
            return;
        }
        self.stop_thread();
        self.path = path.clone();
        self.target = target;
        // Supersede every frame a detached old decoder may still publish.
        self.gen += 1;
        if let Ok(mut g) = self.slot.lock() {
            g.gen = self.gen;
        }
        if let Some(p) = path {
            let stop = Arc::new(AtomicBool::new(false));
            self.stop = Arc::clone(&stop);
            self.handle = mfw::spawn(
                p,
                target.0,
                target.1,
                Arc::clone(&self.slot),
                stop,
                Arc::clone(&self.speed_ctl),
                Arc::clone(&self.int_ctl),
                self.gen,
            );
            self.spawn_seq = self.slot.lock().map(|g| g.seq).unwrap_or(0);
            // The old clip's last frame stays on screen until the new clip
            // decodes its first frame — that is the smooth switch.
        } else {
            // No video selected (manual backdrop theme): drop every trace of
            // the old clip so no stale frame ever flashes over the theme.
            self.last_seq = 0;
            self.tex = None;
            self.blur_tex = None;
            self.blur_tick = 0;
            self.frame = (0, 0);
        }
    }

    /// Picture mode: show the clip's preview PNG directly — no video decoder
    /// is started. Passing `None` just forgets the picture (the last texture
    /// stays on screen until video frames replace it). The same Intensity
    /// contrast/saturation shaping used by video frames is applied here too.
    fn set_picture(&mut self, ctx: &egui::Context, path: Option<PathBuf>, intensity: f32) {
        if self.pic_path == path {
            if self.pic_orig.is_some() && self.tex.is_none() {
                self.pic_inten = f32::NAN;
            }
            self.set_picture_intensity(ctx, intensity);
            return;
        }
        self.pic_path = path.clone();
        let Some(p) = path else {
            self.pic_orig = None;
            return;
        };
        let Some((w, h, rgba)) = fs::read(&p).ok().and_then(|b| decode_png_rgba(&b)) else {
            self.pic_orig = None;
            self.tex = None;
            self.blur_tex = None;
            self.frame = (0, 0);
            return;
        };
        self.pic_orig = Some((w, h, rgba));
        self.pic_inten = f32::NAN;
        self.set_picture_intensity(ctx, intensity);
    }

    /// Re-shape and upload the current picture preview whenever Intensity
    /// changed, mirroring the video decoder's contrast + saturation look.
    fn set_picture_intensity(&mut self, ctx: &egui::Context, intensity: f32) {
        let ii = if intensity.is_finite() {
            intensity.clamp(0.0, 1.5)
        } else {
            1.0
        };
        if (ii - self.pic_inten).abs() < 0.0005 {
            return;
        }
        let Some((w, h, orig)) = self.pic_orig.as_ref() else {
            return;
        };
        let (w, h) = (*w, *h);
        if w == 0 || h == 0 {
            return;
        }
        let shaped = shape_picture_rgba(orig, ii);
        self.pic_inten = ii;

        let (wu, hu) = (w as usize, h as usize);
        let image = egui::ColorImage::from_rgba_unmultiplied([wu, hu], &shaped);
        match &mut self.tex {
            Some(t) => t.set(image, TextureOptions::LINEAR),
            None => {
                self.tex = Some(ctx.load_texture(
                    "wsa-live-wallpaper",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        self.frame = (w, h);
        self.last_seq = 0;

        // Frost snapshot for the glass panes.
        let ds = 8usize;
        let bw = (wu / ds).max(1);
        let bh = (hu / ds).max(1);
        let mut bbuf = Vec::with_capacity(bw * bh * 4);
        for by in 0..bh {
            for bx in 0..bw {
                let (mut r, mut gr, mut b, mut a, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
                for yy in (by * ds)..((by + 1) * ds).min(hu) {
                    for xx in (bx * ds)..((bx + 1) * ds).min(wu) {
                        let o = (yy * wu + xx) * 4;
                        r += shaped[o] as u32;
                        gr += shaped[o + 1] as u32;
                        b += shaped[o + 2] as u32;
                        a += shaped[o + 3] as u32;
                        n += 1;
                    }
                }
                let n = n.max(1);
                bbuf.push((r / n) as u8);
                bbuf.push((gr / n) as u8);
                bbuf.push((b / n) as u8);
                bbuf.push((a / n) as u8);
            }
        }
        let bimg = egui::ColorImage::from_rgba_unmultiplied([bw, bh], &bbuf);
        match &mut self.blur_tex {
            Some(t) => t.set(bimg, TextureOptions::LINEAR),
            None => {
                self.blur_tex = Some(
                    ctx.load_texture("wsa-live-wallpaper-blur", bimg, TextureOptions::LINEAR),
                );
            }
        }
    }

    /// Push the Speed / Intensity slider values to the decoder thread.
    fn set_controls(&self, speed: f32, intensity: f32) {
        self.speed_ctl.store(speed.to_bits(), Ordering::Relaxed);
        self.int_ctl.store(intensity.to_bits(), Ordering::Relaxed);
    }

    /// True once the current clip has published a frame newer than the one
    /// that was on screen when it spawned.
    fn fresh_frame(&self) -> bool {
        self.slot.lock().map(|g| g.seq != self.spawn_seq).unwrap_or(false)
    }

    fn stop_thread(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Never join on the UI thread: a blocked reader would freeze the
        // panel (the old "switch hangs" bug). Dropping the handle detaches
        // the thread; it sees the stop flag and exits on its own.
        self.handle = None;
    }

    /// Upload fresh frames, then keep the repaint cadence alive while the
    /// decoder runs (a finished decoder stops the busy repaint loop).
    fn pump(&mut self, ctx: &egui::Context) {
        if self.handle.is_none() {
            return;
        }
        self.upload(ctx);
        if self.handle.as_ref().is_some_and(|h| h.is_finished()) {
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn upload(&mut self, ctx: &egui::Context) {
        let Ok(g) = self.slot.lock() else {
            return;
        };
        if g.seq == self.last_seq || g.w == 0 || g.h == 0 {
            return;
        }
        let (w, h) = (g.w as usize, g.h as usize);
        if g.rgba.len() < w * h * 4 {
            return;
        }
        let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &g.rgba);
        match &mut self.tex {
            Some(t) => t.set(image, TextureOptions::LINEAR),
            None => {
                self.tex = Some(ctx.load_texture("wsa-live-wallpaper", image, TextureOptions::LINEAR));
            }
        }
        self.frame = (g.w, g.h);
        self.last_seq = g.seq;

        // Frost snapshot for the Control Center glass (every 4th frame).
        self.blur_tick += 1;
        if self.blur_tick % 4 == 0 {
            let ds = 8usize;
            let bw = (w / ds).max(1);
            let bh = (h / ds).max(1);
            let mut bbuf = Vec::with_capacity(bw * bh * 4);
            for by in 0..bh {
                for bx in 0..bw {
                    let (mut r, mut gr, mut b, mut a, mut n) =
                        (0u32, 0u32, 0u32, 0u32, 0u32);
                    for yy in (by * ds)..((by + 1) * ds).min(h) {
                        for xx in (bx * ds)..((bx + 1) * ds).min(w) {
                            let o = (yy * w + xx) * 4;
                            r += g.rgba[o] as u32;
                            gr += g.rgba[o + 1] as u32;
                            b += g.rgba[o + 2] as u32;
                            a += g.rgba[o + 3] as u32;
                            n += 1;
                        }
                    }
                    let n = n.max(1);
                    bbuf.push((r / n) as u8);
                    bbuf.push((gr / n) as u8);
                    bbuf.push((b / n) as u8);
                    bbuf.push((a / n) as u8);
                }
            }
            let bimg = egui::ColorImage::from_rgba_unmultiplied([bw, bh], &bbuf);
            match &mut self.blur_tex {
                Some(t) => t.set(bimg, TextureOptions::LINEAR),
                None => {
                    self.blur_tex = Some(
                        ctx.load_texture("wsa-live-wallpaper-blur", bimg, TextureOptions::LINEAR),
                    );
                }
            }
        }
    }

    /// Aspect-preserving cover fit: texture UVs are inset so the frame fills
    /// `rect` without distortion (cropping the longer axis).
    fn cover_uv(&self, rect: Rect) -> Option<(TextureId, Rect)> {
        let tex = self.tex.as_ref()?;
        let (fw, fh) = self.frame;
        if fw == 0 || fh == 0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
            return None;
        }
        let dest = rect.width() / rect.height();
        let src = fw as f32 / fh as f32;
        let uv = if src > dest {
            let inset = (1.0 - dest / src) * 0.5;
            Rect::from_min_max(Pos2::new(inset, 0.0), Pos2::new(1.0 - inset, 1.0))
        } else {
            let inset = (1.0 - src / dest) * 0.5;
            Rect::from_min_max(Pos2::new(0.0, inset), Pos2::new(1.0, 1.0 - inset))
        };
        Some((tex.id(), uv))
    }

    /// Paint the current frame over `rect`, rounded to the window's bottom
    /// corners so the video can never spill past the rounded card.
    fn paint_into(&self, painter: &egui::Painter, rect: Rect) {
        if let Some((id, uv)) = self.cover_uv(rect) {
            painter.add(
                egui::epaint::RectShape::filled(
                    rect,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: WIN_RADIUS as u8,
                        se: WIN_RADIUS as u8,
                    },
                    Color32::WHITE,
                )
                .with_texture(id, uv),
            );
        }
    }

    /// Paint the current frame clipped to rounded corners (preview strips).
    fn paint_rounded(&self, painter: &egui::Painter, rect: Rect, cr: egui::CornerRadius) {
        if let Some((id, uv)) = self.cover_uv(rect) {
            painter.add(
                egui::epaint::RectShape::filled(rect, cr, Color32::WHITE).with_texture(id, uv),
            );
        }
    }

    /// Blurred backdrop frost for `rect`, UV-mapped inside `content`.
    fn frost(&self, rect: Rect, content: Rect) -> Option<(egui::TextureId, Rect)> {
        let tex = self.blur_tex.as_ref()?;
        let cover = self.cover_uv(content)?.1;
        Some((tex.id(), uv_in(content, rect, cover)))
    }
}

impl Drop for LiveWallpaper {
    fn drop(&mut self) {
        self.stop_thread();
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogKind {
    None,
    RestartRequired,
    BiosVirtualization,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogAction {
    None,
    RestartLater,
    RestartNow,
    BiosClose,
}

struct HelloApp {
    pal: Palette,
    comb: CombBackdrop,
    /// Separate backdrop instance for the Themes page preview strip.
    preview: CombBackdrop,
    live: LiveWallpaper,
    wallpapers: Vec<PathBuf>,
    wall_sel: usize,
    /// True while the live video wallpaper is active; false when a manual
    /// backdrop theme is selected (video keeps its own selection meanwhile).
    live_on: bool,
    last_newest: Option<PathBuf>,
    anim_style: AnimStyle,
    section: AppSection,
    /// Tab-switch animation: source tab + 0..1 progress (1 = settled).
    section_from: AppSection,
    section_t: f32,
    /// One tab switch per swipe: armed, then disarms until the fingers lift.
    swipe_armed: bool,
    swipe_acc: f32,
    /// DSA Next setup flow: 0 = intro, 1 = System Check, 2 = Setup Your PC,
    /// 3 = Install WSA.
    wsa_step: u8,
    /// Current WSA installation state, kept in sync while the app is open:
    /// installed -> "DSA Next"; not installed -> "DSA Next Installer".
    wsa_installed: bool,
    /// Last background check of the WSA installed state.
    wsa_watch_last: Instant,
    /// Title-bar Update button state: update placeholder page + label.
    update_page: bool,
    update_checking: bool,
    /// Original WSA Installer artwork (assets/icon.png), decoded once.
    icon_tex: Option<egui::TextureHandle>,
    /// Real brand PNGs for the About page links (YouTube, GitHub, Buy Me a
    /// Coffee) compiled into the binary; Website reuses `icon_tex`.
    link_tex: [Option<egui::TextureHandle>; 4],
    /// Step 1 System Check result / live progress / worker.
    scan_result: Option<syscheck::ScanResult>,
    scan_progress: Option<syscheck::ScanProgress>,
    scan_rx: Option<std::sync::mpsc::Receiver<syscheck::ScanEvent>>,
    scan_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    scan_checking: bool,
    scan_restart_prompted: bool,
    /// Step 2 Setup Your PC: latest completed WSA Virtualization Bypass result.
    sys_check: Option<syscheck::CheckResult>,
    /// Live sequential progress snapshot for the bypass rows.
    sys_progress: Option<syscheck::CheckProgress>,
    /// Background bypass thread receiver while a scan is running.
    sys_check_rx: Option<std::sync::mpsc::Receiver<syscheck::CheckEvent>>,
    /// Cancellation flag for the active background bypass thread.
    sys_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    sys_checking: bool,
    bypass_restart_prompted: bool,
    /// Modal glass dialog state + materialize animation clock.
    dialog: DialogKind,
    dialog_t: f32,
    restart_countdown: Option<f32>,
    restart_fired: bool,
    cc_open_target: bool,
    cc_open: f32,
    cc_vel: f32,
    cc_age: f32,
    cc_page: CcPage,
    cc_sub: f32,
    /// True while the Themes sub-page is open as the Boot Animation picker
    /// for WSA client.exe instead of the DSA Next app theme picker.
    cc_boot_picker: bool,
    cursor_follow: bool,
    pulse_enabled: bool,
    intensity: f32,
    speed: f32,
    /// Wallpaper as Picture: show one captured frame instead of decoding.
    still_image: bool,
    /// Liquid-Glass strength applied to every glassic component (0..2).
    glass_level: f32,
    /// Apply the glassic effect to the Control Center settings menu too.
    glass_menu: bool,
    /// Vertical scroll of the fixed-height main settings page.
    cc_scroll: f32,
    /// Scroll range implied by the current main-page content height.
    cc_max: f32,
    /// Auto theme changing: on/off, interval (seconds), timer, rng state.
    auto_theme: bool,
    auto_interval: f32,
    auto_timer: f32,
    /// Auto Boot Animation interval (seconds) for WSA client.exe; separate
    /// from the DSA Next app's Auto Theme interval.
    auto_boot_interval: f32,
    /// Boot Animation selection for WSA client.exe. Kept separate from the
    /// DSA Next app theme/backdrop above and persisted under `Boot*` keys;
    /// `AutoBootAnimation` / `LiveBootAnimation` control its behavior there.
    auto_boot_animation: bool,
    live_boot_animation: bool,
    boot_theme: AnimStyle,
    boot_live_on: bool,
    boot_wall_sel: usize,
    /// Auto Update: keep DSA Next updated in the background (hides the
    /// title-bar Update button and reveals Check Update in Settings).
    auto_update: bool,
    /// Show me update: when enabled, WSA client.exe checks for updates in the
    /// background and shows an embedded update prompt in its Texture View
    /// (never auto-applies updates). Persisted under `ShowMeUpdate`.
    show_me_update: bool,
    /// Auto Fix: periodically repair only missing/invalid manifest files.
    auto_fix: bool,
    auto_fix_interval: f32,
    /// Auto Cleanup: delete `.bak` update backups after the selected interval.
    auto_cleanup: bool,
    auto_cleanup_interval: f32,
    /// Last tick that scanned for expired `.bak` backups.
    backup_cleanup_last: Instant,
    /// Manifest-driven file installer / updater state (Install WSA + Update).
    filesync: filesync::State,
    rng_state: u64,
    last_bar_press: Option<(Instant, Pos2)>,
    wave_origin: Vec2,
    wave_last: Instant,
    /// Last settings snapshot written to / read from the registry.
    saved_settings: Persisted,
    /// First frame a setting diverged from `saved_settings` (debounce).
    save_pending_since: Option<Instant>,
    /// Transient glass toast message + expiry time.
    toast: Option<(String, Instant)>,
    /// True once the large taskbar/Alt-Tab icon has been attached to the HWND.
    taskbar_icon_set: bool,
    /// Main window handle for shadow-area cursor polling (click-through).
    hwnd: Option<isize>,
    mouse_passthrough: bool,
    /// Real DSA settings front end (host CLI (dsa.exe ... --json) contract).
    settings: dsa_ui::DsaUiState,
}

impl HelloApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        preload: (LiveWallpaper, Vec<PathBuf>, usize),
        saved: Persisted,
        wsa_installed: bool,
    ) -> Self {
        install_fonts(&cc.egui_ctx);
        let (live, wallpapers, wall_sel) = preload;
        // Keep the preload-selected clip (saved wallpaper or lanterns-dusk)
        // when `rescan_wallpapers` runs below: only a *changed* newest file
        // may reset the picked clip.
        let newest_preloaded = wallpapers.first().cloned();
        let start_theme = AnimStyle::from_label(&saved.theme).unwrap_or(AnimStyle::Hex);
        let start_boot_theme = AnimStyle::from_label(&saved.boot_theme).unwrap_or(AnimStyle::Hex);
        let boot_wall_sel = wallpaper_index_for_name(&wallpapers, &saved.boot_wallpaper).unwrap_or(0);
        let mut app = Self {
            pal: Palette::hive(HiveVariant::Comb),
            comb: CombBackdrop::default(),
            preview: CombBackdrop::default(),
            live,
            wallpapers,
            wall_sel,
            live_on: saved.live_on,
            last_newest: newest_preloaded,
            anim_style: start_theme,
            section: AppSection::DsaNext,
            section_from: AppSection::DsaNext,
            section_t: 1.0,
            swipe_armed: true,
            swipe_acc: 0.0,
            wsa_step: 0,
            wsa_installed,
            wsa_watch_last: Instant::now(),
            update_page: false,
            update_checking: false,
            icon_tex: load_icon_texture(&cc.egui_ctx),
            link_tex: load_link_icon_textures(&cc.egui_ctx),
            scan_result: None,
            scan_progress: None,
            scan_rx: None,
            scan_cancel: None,
            scan_checking: false,
            scan_restart_prompted: false,
            sys_check: None,
            sys_progress: None,
            sys_check_rx: None,
            sys_cancel: None,
            sys_checking: false,
            bypass_restart_prompted: false,
            dialog: DialogKind::None,
            dialog_t: 0.0,
            restart_countdown: None,
            restart_fired: false,
            cc_open_target: false,
            cc_open: 0.0,
            cc_vel: 0.0,
            cc_age: 0.0,
            cc_page: CcPage::Main,
            cc_sub: 0.0,
            cc_boot_picker: false,
            cursor_follow: saved.cursor_follow,
            pulse_enabled: saved.pulse_enabled,
            intensity: saved.intensity,
            still_image: saved.still_image,
            glass_level: saved.glass_level,
            glass_menu: saved.glass_menu,
            speed: saved.speed,
            cc_scroll: 0.0,
            cc_max: 0.0,
            auto_theme: saved.auto_theme,
            auto_interval: saved.auto_interval,
            auto_timer: 0.0,
            auto_boot_interval: saved.auto_boot_interval,
            auto_boot_animation: saved.auto_boot_animation,
            live_boot_animation: saved.live_boot_animation,
            boot_theme: start_boot_theme,
            boot_live_on: saved.boot_live_on,
            boot_wall_sel,
            auto_update: saved.auto_update,
            show_me_update: saved.show_me_update,
            auto_fix: saved.auto_fix,
            auto_fix_interval: saved.auto_fix_interval,
            auto_cleanup: saved.auto_cleanup,
            auto_cleanup_interval: saved.auto_cleanup_interval,
            backup_cleanup_last: Instant::now(),
            filesync: filesync::State::new(),
            rng_state: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| (d.as_nanos() as u64) | 1)
                .unwrap_or(0xD1B5_4A32_D192_ED03),
            last_bar_press: None,
            wave_origin: Vec2::ZERO,
            wave_last: Instant::now(),
            saved_settings: saved,
            save_pending_since: None,
            toast: None,
            taskbar_icon_set: false,
            hwnd: None,
            mouse_passthrough: false,
            settings: dsa_ui::DsaUiState::new(),
        };
        app.taskbar_icon_set = win_icon::apply();
        // Host-style CLI launch (--page, --app, --stack-with, --uninstall-app,
        // --install-apk) lands directly on the matching DSA settings page in
        // its own tab; a normal launch stays on the original Hive home tab.
        let start = dsa_ui::parse_start_args();
        if start.any() {
            let page = app.settings.page;
            let raw_page = start.page.as_deref().unwrap_or("");
            let update_start = matches!(raw_page, "updates" | "update" | "android");
            let sec = if start.app.is_some()
                || start.uninstall_app.is_some()
                || start.install_apk.is_some()
                || page == dsa_ui::DsaPage::Apps
            {
                AppSection::Apps
            } else if page == dsa_ui::DsaPage::About || raw_page == "about" {
                AppSection::About
            } else if update_start
                || page == dsa_ui::DsaPage::General
                || page == dsa_ui::DsaPage::Device
            {
                AppSection::DsaNext
            } else {
                AppSection::AdvancedSettings
            };
            app.section = sec;
            app.section_from = sec;
            app.section_t = 1.0;
            if update_start && app.wsa_installed {
                app.open_update_page();
            }
        }
        // Clear a pending one-time resume entry now that we are running.
        runonce::remove();
        glass_set_level(app.glass_level);
        GLASS_MENU_ON.store(app.glass_menu, Ordering::Relaxed);
        // Upload the frame that main() decoded before the window existed so
        // the very first paint already shows the live wallpaper (no comb flash).
        app.live.upload(&cc.egui_ctx);
        app.rescan_wallpapers(&cc.egui_ctx);
        // Wallpaper as Picture: freeze on the preloaded frame right away.
        if app.still_image && app.live.tex.is_some() {
            app.live.stop_thread();
        }
        app
    }

    /// Current settings as a registry snapshot (theme label + clip filename).
    fn snapshot(&self) -> Persisted {
        let live_wallpaper = self
            .wallpapers
            .get(self.wall_sel)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let boot_wallpaper = self
            .wallpapers
            .get(self.boot_wall_sel)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        Persisted {
            glass_level: self.glass_level,
            glass_menu: self.glass_menu,
            still_image: self.still_image,
            live_on: self.live_on,
            theme: self.anim_style.label().to_string(),
            live_wallpaper,
            intensity: self.intensity,
            speed: self.speed,
            auto_theme: self.auto_theme,
            auto_interval: self.auto_interval,
            auto_boot_interval: self.auto_boot_interval,
            auto_boot_animation: self.auto_boot_animation,
            live_boot_animation: self.live_boot_animation,
            boot_theme: self.boot_theme.label().to_string(),
            boot_live_on: self.boot_live_on,
            boot_wallpaper,
            auto_update: self.auto_update,
            show_me_update: self.show_me_update,
            auto_fix: self.auto_fix,
            auto_fix_interval: self.auto_fix_interval,
            auto_cleanup: self.auto_cleanup,
            auto_cleanup_interval: self.auto_cleanup_interval,
            cursor_follow: self.cursor_follow,
            pulse_enabled: self.pulse_enabled,
        }
    }

    /// Discover wallpaper videos (startup + every Control Center open) and
    /// auto-pick `lanterns-dusk` as the default clip — falling back to the
    /// newest one when it isn't in the folder.
    fn rescan_wallpapers(&mut self, ctx: &egui::Context) {
        let old_boot_name = self
            .wallpapers
            .get(self.boot_wall_sel)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        self.wallpapers = scan_wallpapers();
        self.boot_wall_sel =
            wallpaper_index_for_name(&self.wallpapers, &old_boot_name).unwrap_or(0);
        let newest = self.wallpapers.first().cloned();
        if newest != self.last_newest {
            self.wall_sel = self
                .wallpapers
                .iter()
                .position(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.eq_ignore_ascii_case("lanterns-dusk.mp4"))
                })
                .unwrap_or(0);
            self.last_newest = newest;
        }
        if self.wall_sel >= self.wallpapers.len() {
            self.wall_sel = 0;
        }
        self.apply_wallpaper(ctx);
    }

    /// Hand the current selection (and content-sized decode box) to the player.
    /// With "Wallpaper as Picture" on, the clip's preview PNG is applied
    /// directly (no video decode at all); otherwise the clip is played.
    fn apply_wallpaper(&mut self, ctx: &egui::Context) {
        let ppp = ctx.pixels_per_point();
        let tw = ((WP_TARGET_W as f32 * ppp).round() as u32).clamp(320, 1600) & !1;
        let th = ((WP_TARGET_H as f32 * ppp).round() as u32).clamp(200, 1200) & !1;
        let desired = if self.live_on {
            self.wallpapers.get(self.wall_sel).cloned()
        } else {
            None
        };
        if self.still_image {
            if let Some(pic) = desired.as_ref().and_then(|v| picture_for(v)) {
                if self.live.path.is_some() || self.live.handle.is_some() {
                    self.live.set_path(None, (tw, th));
                }
                self.live.set_picture(ctx, Some(pic), self.intensity);
                return;
            }
        }
        self.live.set_picture(ctx, None, self.intensity);
        self.live.set_path(desired, (tw, th));
    }

    /// Show a short floating glass toast (used when an action is unavailable).
    fn show_toast(&mut self, msg: &str) {
        self.toast = Some((
            msg.to_string(),
            Instant::now() + Duration::from_millis(2400),
        ));
    }

    /// Show the DSA Next Update page and close Control Center. Fetches a fresh
    /// manifest and runs a fresh local file scan unless a download is active.
    fn open_update_page(&mut self) {
        if !self.wsa_installed {
            self.update_page = false;
            self.update_checking = false;
            self.show_toast("Install DSA Next first");
            return;
        }
        self.update_page = true;
        self.cc_open_target = false;
        self.cc_page = CcPage::Main;
        self.cc_boot_picker = false;
        self.cc_sub = 0.0;
        self.set_section(AppSection::DsaNext);
        if self.filesync.phase != filesync::Phase::Syncing {
            self.filesync.start_check(false);
        }
        self.update_checking = self.filesync.phase == filesync::Phase::Checking;
    }

    /// Enter the Install WSA step and start the manifest / file check.
    fn open_install_page(&mut self) {
        self.wsa_step = 3;
        self.filesync.start_check(false);
        self.filesync.list_scroll = 0.0;
    }

    /// Start downloading/updating either one file or every actionable file.
    fn start_file_sync(&mut self, only: Option<usize>) {
        if self.filesync.start_sync(only, false, false, false) && self.update_page {
            self.update_checking = false;
        }
    }

    /// Drain file-sync worker events and let Auto Update / Auto Fix schedule
    /// background refresh / repair passes.
    fn poll_filesync(&mut self, ctx: &egui::Context) {
        self.filesync.auto_update = self.auto_update;
        self.filesync.set_show_me_update(self.show_me_update);
        self.filesync.auto_fix = self.auto_fix;
        self.filesync.auto_fix_interval = self.auto_fix_interval;
        self.filesync.wsa_installed = self.wsa_installed;
        self.filesync.tick(ctx);
        self.update_checking =
            self.update_page && self.filesync.phase == filesync::Phase::Checking;
        if self.auto_cleanup {
            let scan_every = Duration::from_secs(5);
            if self.backup_cleanup_last.elapsed() >= scan_every {
                self.backup_cleanup_last = Instant::now();
                let age = Duration::from_secs_f32((self.auto_cleanup_interval * 60.0).max(1.0));
                let _ = self.filesync.cleanup_backup_files(Some(age));
            }
            let rem = scan_every.saturating_sub(self.backup_cleanup_last.elapsed());
            ctx.request_repaint_after(rem.max(Duration::from_millis(250)));
        }
    }

    /// Hide the Update page and stop the Checking Update state.
    fn close_update_page(&mut self) {
        self.update_page = false;
        self.update_checking = false;
    }

    /// Clicking Update / Check Update again closes the Update page.
    fn toggle_update_page(&mut self) {
        if self.update_page {
            self.close_update_page();
        } else if self.wsa_installed {
            self.open_update_page();
        } else {
            self.show_toast("Install DSA Next first");
        }
    }

    /// Apple-style tab switch: remember the source tab, then the paint loop
    /// replays a slide+fade from it to `next`.
    fn set_section(&mut self, next: AppSection) {
        if next != self.section {
            match next {
                AppSection::DsaNext => {
                    if !self.settings.page.in_dsa_next_nav() {
                        self.settings.select_page(dsa_ui::DsaPage::General);
                    }
                }
                AppSection::Apps => self.settings.select_page(dsa_ui::DsaPage::Apps),
                AppSection::About => self.settings.select_page(dsa_ui::DsaPage::About),
                AppSection::AdvancedSettings => {
                    if !self.settings.page.in_nav() {
                        self.settings.select_page(dsa_ui::DsaPage::Memory);
                    }
                }
            }
            self.section_from = self.section;
            self.section = next;
            self.section_t = 0.0;
        }
    }

    /// Drop all in-memory System Check state and cancel its worker.
    fn reset_scan(&mut self) {
        if let Some(cancel) = self.scan_cancel.take() {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.scan_result = None;
        self.scan_progress = None;
        self.scan_rx = None;
        self.scan_checking = false;
        self.scan_restart_prompted = false;
    }

    /// Drop all in-memory bypass state and cancel the current worker.
    fn reset_sys_check(&mut self) {
        if let Some(cancel) = self.sys_cancel.take() {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.sys_check = None;
        self.sys_progress = None;
        self.sys_check_rx = None;
        self.sys_checking = false;
        self.bypass_restart_prompted = false;
    }

    /// Clear any open glass dialog and its restart countdown state.
    fn clear_dialog(&mut self) {
        self.dialog = DialogKind::None;
        self.dialog_t = 0.0;
        self.restart_countdown = None;
        self.restart_fired = false;
    }

    /// Back / shortcut reset: cancel both workers, clear all results + dialog.
    fn reset_setup_state(&mut self) {
        self.reset_scan();
        self.reset_sys_check();
        self.filesync.reset();
        self.clear_dialog();
    }

    /// Start the System Check scan on a background thread.
    fn start_scan(&mut self) {
        self.reset_scan();
        self.scan_progress = Some(syscheck::ScanProgress::initial());
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.scan_cancel = Some(cancel.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        self.scan_rx = Some(rx);
        self.scan_checking = true;
        thread::spawn(move || {
            let res = syscheck::run_scan(cancel, |p| {
                let _ = tx.send(syscheck::ScanEvent::Progress(p));
            });
            let _ = tx.send(syscheck::ScanEvent::Done(res));
        });
    }

    /// Enable the missing Windows features sequentially, then rescan.
    fn start_sys_enable(&mut self, missing: [bool; 4]) {
        self.reset_scan();
        self.scan_progress = Some(syscheck::ScanProgress::initial());
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.scan_cancel = Some(cancel.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        self.scan_rx = Some(rx);
        self.scan_checking = true;
        thread::spawn(move || {
            let res = syscheck::enable_features_and_scan(cancel, missing, |p| {
                let _ = tx.send(syscheck::ScanEvent::Progress(p));
            });
            let _ = tx.send(syscheck::ScanEvent::Done(res));
        });
    }

    /// Start the WSA Virtualization Bypass on a background thread. Any prior
    /// result/worker is cleared first so this always rescans from the start.
    fn start_sys_check(&mut self) {
        self.reset_sys_check();
        self.sys_progress = Some(syscheck::CheckProgress::initial());
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.sys_cancel = Some(cancel.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        self.sys_check_rx = Some(rx);
        self.sys_checking = true;
        thread::spawn(move || {
            let res = syscheck::run(cancel, |p| {
                let _ = tx.send(syscheck::CheckEvent::Progress(p));
            });
            let _ = tx.send(syscheck::CheckEvent::Done(res));
        });
    }

    /// Open the Restart Required glass dialog (registers the one-time
    /// RunOnce entry so Restart Later / Restart Now both keep it).
    fn open_restart_dialog(&mut self) {
        if self.dialog != DialogKind::RestartRequired {
            self.dialog = DialogKind::RestartRequired;
            self.dialog_t = 0.0;
            self.restart_countdown = None;
            self.restart_fired = false;
            runonce::register();
        }
    }

    /// Open the BIOS virtualization glass dialog (Close registers RunOnce).
    fn open_bios_dialog(&mut self) {
        if self.dialog == DialogKind::None {
            self.dialog = DialogKind::BiosVirtualization;
            self.dialog_t = 0.0;
            self.restart_countdown = None;
            self.restart_fired = false;
        }
    }

    /// Poll both background setup workers without blocking the paint loop.
    fn poll_sys_tasks(&mut self, ctx: &egui::Context) {
        // System Check scan / feature enable worker.
        let mut new_scan_progress: Option<syscheck::ScanProgress> = None;
        let mut scan_result: Option<syscheck::ScanResult> = None;
        let mut scan_failed = false;
        if let Some(rx) = self.scan_rx.as_ref() {
            loop {
                match rx.try_recv() {
                    Ok(syscheck::ScanEvent::Progress(p)) => new_scan_progress = Some(p),
                    Ok(syscheck::ScanEvent::Done(res)) => {
                        scan_result = Some(res);
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        scan_failed = true;
                        break;
                    }
                }
            }
        }
        if let Some(p) = new_scan_progress {
            self.scan_progress = Some(p);
        }
        if let Some(res) = scan_result {
            let need_restart = res.restart_needed;
            self.scan_result = Some(res);
            self.scan_rx = None;
            self.scan_checking = false;
            if need_restart && !self.scan_restart_prompted && self.wsa_step == 1 {
                self.scan_restart_prompted = true;
                self.open_restart_dialog();
            }
        } else if scan_failed {
            self.scan_result = Some(syscheck::failed_scan_result());
            self.scan_rx = None;
            self.scan_checking = false;
        }

        // Setup Your PC bypass worker.
        let mut new_progress: Option<syscheck::CheckProgress> = None;
        let mut check_result: Option<syscheck::CheckResult> = None;
        let mut check_failed = false;
        if let Some(rx) = self.sys_check_rx.as_ref() {
            loop {
                match rx.try_recv() {
                    Ok(syscheck::CheckEvent::Progress(p)) => {
                        new_progress = Some(p);
                    }
                    Ok(syscheck::CheckEvent::Done(res)) => {
                        check_result = Some(res);
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        check_failed = true;
                        break;
                    }
                }
            }
        }
        if let Some(p) = new_progress {
            self.sys_progress = Some(p);
        }
        if let Some(res) = check_result {
            let need_restart = res.restart_needed;
            self.sys_check = Some(res);
            self.sys_check_rx = None;
            self.sys_checking = false;
            if need_restart && !self.bypass_restart_prompted && self.wsa_step == 2 {
                self.bypass_restart_prompted = true;
                self.open_restart_dialog();
            }
        } else if check_failed {
            self.sys_check = Some(syscheck::CheckResult {
                rows: [syscheck::RowState {
                    phase: syscheck::RowPhase::Done,
                    detail: "Unknown",
                }; 6],
                restart_needed: false,
            });
            self.sys_check_rx = None;
            self.sys_checking = false;
        }

        if self.scan_checking || self.sys_checking {
            ctx.request_repaint_after(std::time::Duration::from_millis(70));
        }
    }

    /// Watch the WSA installation state while the app stays open. Installing
    /// or uninstalling WSA elsewhere automatically swaps the Installer flow
    /// and the DSA Next page without restarting the app.
    fn poll_wsa_installed(&mut self, ctx: &egui::Context) {
        const WSA_WATCH_INTERVAL: Duration = Duration::from_millis(700);
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.wsa_watch_last);
        if elapsed < WSA_WATCH_INTERVAL {
            ctx.request_repaint_after(WSA_WATCH_INTERVAL - elapsed);
            return;
        }
        self.wsa_watch_last = now;
        let installed = wsa_check::is_installed();
        if installed != self.wsa_installed {
            self.wsa_installed = installed;
            if self.update_page {
                // The DSA Next Update page owns this view: installing or
                // uninstalling WSA must never jump away from it or reset the
                // file list while the user is looking at the update status.
                ctx.request_repaint();
            } else {
                self.wsa_step = 0;
                self.update_checking = false;
                self.reset_setup_state();
                self.set_section(AppSection::DsaNext);
                ctx.request_repaint();
            }
        }
        ctx.request_repaint_after(WSA_WATCH_INTERVAL);
    }

    /// Backdrop frost under `rect`: live wallpaper first (only while it is the
    /// active theme), comb theme fallback. Never let a leftover picture frost
    /// bleed onto a manual backdrop theme's cards/tabs/settings menu.
    fn frost_for(&self, rect: Rect, content: Rect) -> Option<(egui::TextureId, Rect)> {
        if self.live_on {
            if let Some(f) = self.live.frost(rect, content) {
                return Some(f);
            }
        }
        self.comb.frost(rect, content)
    }

    /// Toggle OS mouse passthrough when the cursor is over the transparent
    /// shadow/corner area outside the visible card, so clicks there fall
    /// through to the window underneath (same behavior as WSA client.exe).
    /// Polls the global cursor at ~60 Hz while passthrough is active so
    /// re-entry into the card is instant.
    fn update_mouse_passthrough(&mut self, ctx: &egui::Context, main_rect: Option<Rect>) {
        let Some(hwnd) = self.hwnd else {
            return;
        };
        let Some((cx, cy)) = win_mouse::cursor_client_pos(hwnd) else {
            return;
        };
        let ppp = ctx.pixels_per_point().max(0.1);
        let pos = Pos2::new(cx as f32 / ppp, cy as f32 / ppp);
        let inside = main_rect.is_some_and(|r| point_in_rounded_rect(r, WIN_RADIUS, pos, 4.0));
        let pointer_down = ctx.input(|i| i.pointer.primary_down());
        let over_window = ctx.screen_rect().contains(pos);
        let want = over_window && !inside && !pointer_down;
        if want != self.mouse_passthrough {
            self.mouse_passthrough = want;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(want));
        }
        if self.mouse_passthrough {
            ctx.request_repaint_after(Duration::from_millis(12));
        }
    }
}

/// Hit-test a point against a rounded rectangle expanded by `pad` points.
fn point_in_rounded_rect(rect: Rect, radius: f32, pos: Pos2, pad: f32) -> bool {
    let r = rect.expand(pad);
    if !r.contains(pos) {
        return false;
    }
    let cr = radius + pad;
    let cx = if pos.x < r.left() + cr {
        r.left() + cr
    } else if pos.x > r.right() - cr {
        r.right() - cr
    } else {
        return true;
    };
    let cy = if pos.y < r.top() + cr {
        r.top() + cr
    } else if pos.y > r.bottom() - cr {
        r.bottom() - cr
    } else {
        return true;
    };
    (pos - Pos2::new(cx, cy)).length() <= cr
}

impl eframe::App for HelloApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // winit only supplies ICON_SMALL from RGBA; Windows' taskbar and
        // Alt-Tab need ICON_BIG as well. Attach the ICO from the EXE resource
        // (or assets\icon.ico) as soon as the HWND exists.
        if !self.taskbar_icon_set {
            self.taskbar_icon_set = win_icon::apply();
        }
        if self.hwnd.is_none() {
            self.hwnd = win_icon::hwnd();
        }
        // Keep the global glass strength / menu-glass flags in sync with UI.
        glass_set_level(self.glass_level);
        GLASS_MENU_ON.store(self.glass_menu, Ordering::Relaxed);
        // Keyboard shortcuts: 1-9 pick backdrop theme, Esc steps back / closes CC.
        // Everything is blocked while a modal glass dialog is up.
        let mut theme_picked = false;
        if self.dialog == DialogKind::None && !ctx.wants_keyboard_input() {
            ctx.input(|i| {
                let keys = [
                    egui::Key::Num1,
                    egui::Key::Num2,
                    egui::Key::Num3,
                    egui::Key::Num4,
                    egui::Key::Num5,
                    egui::Key::Num6,
                    egui::Key::Num7,
                    egui::Key::Num8,
                    egui::Key::Num9,
                ];
                for (idx, k) in keys.iter().enumerate() {
                    if i.key_pressed(*k) {
                        self.anim_style = AnimStyle::ALL[idx];
                        theme_picked = true;
                    }
                }
                // Left/Right switch app tabs (W → Apps → Advanced → About),
                // same as a two-finger trackpad swipe — see the swipe handler
                // below; both funnel through `set_section`.
                if i.key_pressed(egui::Key::ArrowRight) {
                    let idx = AppSection::ALL.iter().position(|s| *s == self.section).unwrap_or(0);
                    let next = AppSection::ALL[(idx + 1) % AppSection::ALL.len()];
                    self.set_section(next);
                } else if i.key_pressed(egui::Key::ArrowLeft) {
                    let idx = AppSection::ALL.iter().position(|s| *s == self.section).unwrap_or(0);
                    let next =
                        AppSection::ALL[(idx + AppSection::ALL.len() - 1) % AppSection::ALL.len()];
                    self.set_section(next);
                }
                if i.key_pressed(egui::Key::Escape) && self.cc_open_target {
                    if self.cc_page == CcPage::Themes {
                        self.cc_page = CcPage::Main;
                        self.cc_boot_picker = false;
                        self.cc_age = 0.0;
                    } else {
                        self.cc_open_target = false;
                    }
                }
            });
        }
        // Choosing a backdrop theme (keys / arrows) retires the live video,
        // exactly like clicking its row in the Themes page.
        if theme_picked {
            self.live_on = false;
            self.apply_wallpaper(ctx);
        }

        let now = Instant::now();
        let dt = now.duration_since(self.wave_last).as_secs_f32().clamp(0.0, 0.1);
        self.wave_last = now;
        // Advance background system-check / feature-enable workers.
        self.poll_sys_tasks(ctx);
        // Keep the Installer <-> DSA Next state in sync with WSA installs or
        // uninstalls made elsewhere while the app stays open.
        self.poll_wsa_installed(ctx);
        // Drain manifest check / download worker events.
        self.poll_filesync(ctx);

        // Expire transient toast messages.
        let toast_expired = self
            .toast
            .as_ref()
            .is_some_and(|(_, until)| Instant::now() >= *until);
        if toast_expired {
            self.toast = None;
        } else if self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        // Modal dialog materialize animation + Restart Now countdown.
        if self.dialog != DialogKind::None {
            if self.dialog_t < 1.0 {
                self.dialog_t = (self.dialog_t + dt / 0.18).min(1.0);
            }
            if self.dialog == DialogKind::RestartRequired {
                if let Some(rem) = self.restart_countdown {
                    let next = rem - dt;
                    self.restart_countdown = Some(next.max(0.0));
                    if next <= 0.0 && !self.restart_fired {
                        self.restart_fired = true;
                        thread::spawn(syscheck::restart_pc);
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        } else {
            self.dialog_t = 0.0;
        }

        // Two-finger trackpad swipe (left/right) = the arrow keys: switch
        // app tabs. Edge-triggered: the gesture's travel is accumulated and
        // fires exactly ONE tab change, then re-arms only after the fingers
        // come back to rest — no more rapid multi-tab skipping.
        let swipe_dx = if self.dialog == DialogKind::None && !ctx.wants_keyboard_input() {
            ctx.input(|i| i.smooth_scroll_delta.x)
        } else {
            0.0
        };
        if self.dialog != DialogKind::None {
            self.swipe_armed = true;
            self.swipe_acc = 0.0;
        } else if swipe_dx.abs() < 6.0 {
            self.swipe_armed = true;
            self.swipe_acc = 0.0;
        } else if self.swipe_armed {
            self.swipe_acc += swipe_dx;
            if self.swipe_acc.abs() >= 170.0 {
                let dir = self.swipe_acc.signum();
                self.swipe_armed = false;
                self.swipe_acc = 0.0;
                let idx = AppSection::ALL.iter().position(|s| *s == self.section).unwrap_or(0);
                let n = AppSection::ALL.len();
                let next = if dir > 0.0 {
                    AppSection::ALL[(idx + 1) % n]
                } else {
                    AppSection::ALL[(idx + n - 1) % n]
                };
                self.set_section(next);
            }
        }

        // Drive the Apple-style tab-switch animation to completion.
        if self.section_t < 1.0 {
            // Smooth ease-in-out over ~0.15 s; repaint at display rate so
            // the slide never steps at the 30 fps backdrop cadence.
            self.section_t = (self.section_t + dt / 0.15).min(1.0);
            ctx.request_repaint();
        }

        // The Speed / Intensity sliders drive the video too: speed paces the
        // decoder thread, intensity shapes every decoded frame and the PNG
        // picture wallpaper preview.
        self.live.set_controls(self.speed, self.intensity);
        self.live.set_picture_intensity(ctx, self.intensity);

        // "Wallpaper as Picture": freeze on a single frame. Once the clip has
        // delivered one frame the decoder thread is stopped, so the texture
        // keeps showing it with zero decode/CPU load. Toggling off restarts
        // playback through set_path's retry path.
        if self.still_image {
            if self.live.handle.is_some() && self.live.fresh_frame() {
                self.live.stop_thread();
            }
        } else if self.live.path.is_some() && self.live.handle.is_none() {
            let p = self.live.path.clone();
            let t = self.live.target;
            self.live.set_path(p, t);
        }

        // Auto theme changing: swap to a different random theme (backdrops
        // and the live wallpaper alike) once the interval elapses.
        if self.auto_theme {
            self.auto_timer += dt;
            if self.auto_timer >= self.auto_interval {
                self.auto_timer = 0.0;
                let n_styles = AnimStyle::ALL.len();
                let has_clips = !self.wallpapers.is_empty();
                let n = n_styles + usize::from(has_clips);
                if n > 1 {
                    // xorshift64* — randomness without an extra crate.
                    let mut r = self.rng_state;
                    r ^= r << 13;
                    r ^= r >> 7;
                    r ^= r << 17;
                    self.rng_state = r | 1;
                    let cur = if self.live_on && has_clips {
                        n_styles
                    } else {
                        self.anim_style as usize
                    };
                    // Pick uniformly from every option except the current one.
                    let mut pick = (r as usize) % (n - 1);
                    if pick >= cur {
                        pick += 1;
                    }
                    if pick >= n_styles {
                        self.live_on = true;
                    } else {
                        self.anim_style = AnimStyle::ALL[pick];
                        self.live_on = false;
                    }
                    self.apply_wallpaper(ctx);
                }
            }
        }

        // macOS Tahoe spring: the popover materializes with a soft overshoot
        // anchored at the gear (open: omega 27, zeta 0.76 / close: 34, 0.90).
        // Semi-implicit Euler diverges once a single step gets long (the old
        // 50 ms cap sat past the stability limit), which made the panel flash
        // on slower frames — long frames are now sub-stepped instead.
        let (goal, omega, zeta) = if self.cc_open_target {
            (1.0, 27.0, 0.76)
        } else {
            (0.0, 34.0, 0.90)
        };
        let steps = ((dt / 0.008).ceil() as i32).clamp(1, 16);
        let sdt = dt / steps as f32;
        for _ in 0..steps {
            let accel =
                (goal - self.cc_open) * omega * omega - self.cc_vel * 2.0 * zeta * omega;
            self.cc_vel += accel * sdt;
            self.cc_open += self.cc_vel * sdt;
        }
        // Numerical guard: a runaway step can never fling the panel around.
        self.cc_open = self.cc_open.clamp(-0.5, 1.5);
        self.cc_vel = self.cc_vel.clamp(-60.0, 60.0);
        if (self.cc_open - goal).abs() < 0.002 && self.cc_vel.abs() < 0.02 {
            self.cc_open = goal;
            self.cc_vel = 0.0;
        }
        // Row stagger clock: counts while open, freezes during close, resets
        // once the panel has fully faded away.
        if self.cc_open_target {
            self.cc_age += dt;
        } else if self.cc_open < 0.01 {
            self.cc_age = 0.0;
        }
        let sub_goal = if self.cc_page == CcPage::Themes { 1.0 } else { 0.0 };
        self.cc_sub += (sub_goal - self.cc_sub) * (1.0 - (-dt * 15.0).exp());
        if (self.cc_sub - sub_goal).abs() < 0.002 {
            self.cc_sub = sub_goal;
        }
        if (self.cc_open - goal).abs() > 0.001
            || self.cc_vel.abs() > 0.001
            || (self.cc_sub - sub_goal).abs() > 0.001
        {
            ctx.request_repaint();
        }

        let dialog_open = self.dialog != DialogKind::None;
        let pal = self.pal.clone();
        let win_cr = egui::CornerRadius::same(WIN_RADIUS as u8);
        let bar_cr = egui::CornerRadius {
            nw: WIN_RADIUS as u8,
            ne: WIN_RADIUS as u8,
            sw: 0,
            se: 0,
        };

        let mut visible_rect: Option<Rect> = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                // The native client area IS the visible card: no transparent
                // shadow padding around it, so window groups/snapping leave no
                // dead space and never cover a neighbouring window.
                let rect = full;
                visible_rect = Some(rect);
                let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), BAR_H));
                let content_rect = Rect::from_min_max(Pos2::new(rect.left(), bar.bottom()), rect.max);
                // Cloned so the `ui` borrow ends here — `set_clip_rect`
                // below needs `&mut ui`, and the window outline at the end
                // must keep the window clip, not the panel clip.
                let painter = &ui.painter().clone();

                // 1) Rounded base surface card.
                painter.rect_filled(rect, win_cr, pal.surface);

                // 3) Multi-style animated backdrop strictly BELOW the title bar.
                let target = if self.cursor_follow {
                    ctx.input(|i| i.pointer.hover_pos())
                        .filter(|p| content_rect.contains(*p))
                        .map(|p| Vec2::new(p.x - content_rect.left(), p.y - content_rect.top()))
                        .unwrap_or(self.wave_origin)
                } else {
                    Vec2::new(content_rect.width() * 0.5, content_rect.height() * 0.5)
                };
                let alpha = 1.0 - (-dt * 12.0).exp();
                self.wave_origin += (target - self.wave_origin) * alpha;
                let origin = (self.wave_origin.x, self.wave_origin.y);
                let style = comb_from_palette(
                    self.anim_style,
                    &pal,
                    origin,
                    self.intensity,
                    self.speed,
                    self.pulse_enabled,
                );
                self.comb.paint(ui, content_rect, style);

                // 3a) Live wallpaper video (decoded in Rust, no external exe)
                // plays over the comb backdrop while it is the active theme;
                // a manual backdrop theme turns playback off entirely.
                if self.live_on {
                    self.live.pump(ctx);
                    self.live.paint_into(painter, content_rect);
                }

                // Shared call-to-action interaction for the rect that carries
                // either the intro Next button or the Installer shortcut.
                // Only ONE interaction is registered, otherwise a second
                // overlapping widget steals the click and Next never fires.
                // Hit-tested before the page paints so hover feeds the draw.
                let next_active =
                    !dialog_open
                        && !self.wsa_installed
                        && !self.update_page
                        && self.section == AppSection::DsaNext
                        && self.section_t >= 0.999
                        && self.wsa_step == 0;
                let installer_active = !dialog_open
                    && !self.wsa_installed
                    && matches!(
                        self.section,
                        AppSection::Apps | AppSection::AdvancedSettings
                    )
                    && self.section_t >= 0.999;
                let step1_cta_ready = !dialog_open
                    && !self.wsa_installed
                    && !self.update_page
                    && self.section == AppSection::DsaNext
                    && self.section_t >= 0.999
                    && self.wsa_step == 1
                    && !self.scan_checking
                    && self.scan_result.is_some();
                let step2_cta_ready = !dialog_open
                    && !self.wsa_installed
                    && !self.update_page
                    && self.section == AppSection::DsaNext
                    && self.section_t >= 0.999
                    && self.wsa_step == 2
                    && !self.sys_checking
                    && self.sys_check.is_some();
                let cta_resp =
                    if next_active || installer_active || step1_cta_ready || step2_cta_ready {
                        Some(ui.interact(
                            dsa_next_rect(content_rect),
                            ui.id().with("wsa-cta"),
                            Sense::click(),
                        ))
                    } else {
                        None
                    };
                let cta_hover = cta_resp.as_ref().is_some_and(|r| r.hovered());
                let cta_clicked = cta_resp.as_ref().is_some_and(|r| r.clicked());
                let next_hover = next_active && cta_hover;
                let installer_hover = installer_active && cta_hover;
                let step_cta_hover = if self.wsa_step == 1 {
                    step1_cta_ready && cta_hover
                } else if self.wsa_step == 2 {
                    step2_cta_ready && cta_hover
                } else {
                    next_hover
                };
                if cta_hover {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }

                // Texture ids for the About page's real PNG link icons.
                let about_link_icons: [Option<egui::TextureId>; 4] = [
                    self.link_tex[0].as_ref().map(|t| t.id()),
                    self.link_tex[1].as_ref().map(|t| t.id()),
                    self.link_tex[2].as_ref().map(|t| t.id()),
                    // Website uses a vector globe glyph (see paint_icon_globe).
                    None,
                ];
                let sys_time = ctx.input(|i| i.time) as f32;
                let mut fs_action = filesync::UiAction::default();
                let fs_cta_live = !dialog_open
                    && self.section == AppSection::DsaNext
                    && self.section_t >= 0.999;

                // 3b) Active app section view (DSA Next shows the setup flow).
                // Apple-style tab switch: smooth ease-in-out over ~0.15 s.
                {
                    let e = section_ease(self.section_t);
                    let idx_of = |s: AppSection| {
                        AppSection::ALL.iter().position(|x| *x == s).unwrap_or(0) as f32
                    };
                    let cur = idx_of(self.section);
                    let prev = idx_of(self.section_from);
                    let dir = if cur >= prev { 1.0 } else { -1.0 };
                    let slide = 30.0_f32;
                    // Backdrop frost resolver for the card's glass body.
                    let frost = |r: Rect| self.frost_for(r, content_rect);
                    // Glass cards behind the DSA settings surface: DSA Next
                    // and Advanced Settings use a separate navigation card and
                    // content card with a real gap; Apps uses one content card.
                    let paint_settings_cards = |sec: AppSection, off: Vec2, a: f32| {
                        let panel = dsa_settings_panel_rect(content_rect).translate(off);
                        let cr = egui::CornerRadius::same(14);
                        let with_sidebar = matches!(
                            sec,
                            AppSection::DsaNext | AppSection::AdvancedSettings
                        );
                        if with_sidebar {
                            for card in [
                                dsa_sidebar_card_rect(panel),
                                dsa_content_card_rect(panel),
                            ] {
                                paint_glass(
                                    painter,
                                    card,
                                    cr,
                                    frost(card),
                                    0x121116,
                                    0.62,
                                    a,
                                    1.0,
                                );
                                painter.rect_stroke(
                                    card,
                                    cr,
                                    Stroke::new(
                                        1.0_f32,
                                        with_alpha(rgba(0xFFFFFF, 0.16), a),
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                            }
                        } else {
                            paint_glass(
                                painter,
                                panel,
                                cr,
                                frost(panel),
                                0x121116,
                                0.62,
                                a,
                                1.0,
                            );
                            painter.rect_stroke(
                                panel,
                                cr,
                                Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.16), a)),
                                egui::StrokeKind::Inside,
                            );
                        }
                    };
                    let mut paint_one =
                        |ui: &mut egui::Ui, sec: AppSection, off: Vec2, a: f32| match sec {
                            AppSection::DsaNext => {
                                if self.update_page {
                                    paint_status_page(
                                        Some(&mut *ui),
                                        painter,
                                        content_rect,
                                        off,
                                        a,
                                        self.icon_tex.as_ref().map(|t| t.id()),
                                        &frost,
                                        "DSA Next Update",
                                        StatusBody::FileSync {
                                            state: &self.filesync,
                                            mode: filesync::ViewMode::Update,
                                            action: &mut fs_action,
                                            time: sys_time,
                                        },
                                    );
                                    paint_file_sync_cta(
                                        if fs_cta_live { Some(ui) } else { None },
                                        painter,
                                        content_rect,
                                        off,
                                        a,
                                        &frost,
                                        &self.filesync,
                                        filesync::ViewMode::Update,
                                        &mut fs_action,
                                    );
                                } else if !self.wsa_installed {
                                    paint_wsa_intro(
                                        Some(&mut *ui),
                                        painter,
                                        content_rect,
                                        off,
                                        a,
                                        self.wsa_step,
                                        self.anim_style.accent(),
                                        self.icon_tex.as_ref().map(|t| t.id()),
                                        &frost,
                                        step_cta_hover,
                                        self.scan_result.as_ref(),
                                        self.scan_progress.as_ref(),
                                        self.scan_checking,
                                        self.sys_check.as_ref(),
                                        self.sys_progress.as_ref(),
                                        self.sys_checking,
                                        sys_time,
                                        &self.filesync,
                                        &mut fs_action,
                                    );
                                    if self.wsa_step >= 3 {
                                        paint_file_sync_cta(
                                            if fs_cta_live { Some(ui) } else { None },
                                            painter,
                                            content_rect,
                                            off,
                                            a,
                                            &frost,
                                            &self.filesync,
                                            filesync::ViewMode::Install,
                                            &mut fs_action,
                                        );
                                    }
                                } else {
                                    paint_settings_cards(sec, off, a);
                                }
                            }
                            AppSection::Apps | AppSection::AdvancedSettings => {
                                if self.wsa_installed {
                                    paint_settings_cards(sec, off, a);
                                } else {
                                    paint_wsa_not_installed(
                                        painter,
                                        content_rect,
                                        off,
                                        a,
                                        self.icon_tex.as_ref().map(|t| t.id()),
                                        self.anim_style.accent(),
                                        &frost,
                                        installer_hover,
                                    );
                                }
                            }
                            AppSection::About => paint_about(
                                ui,
                                painter,
                                content_rect,
                                off,
                                a,
                                self.icon_tex.as_ref().map(|t| t.id()),
                                &frost,
                                about_link_icons,
                            ),
                        };
                    if self.section_t < 1.0 && self.section_from != self.section {
                        // Outgoing page fades faster than the incoming one so
                        // the two layouts don't visibly double-expose.
                        let a_out = (1.0 - e).powi(2);
                        paint_one(
                            ui,
                            self.section_from,
                            Vec2::new(-dir * slide * e, 0.0),
                            a_out,
                        );
                        paint_one(
                            ui,
                            self.section,
                            Vec2::new(dir * slide * (1.0 - e), 0.0),
                            e,
                        );
                    } else {
                        paint_one(ui, self.section, Vec2::ZERO, 1.0);
                    }
                }

                // Apply the Install WSA / Update page interactions gathered
                // while the page was painted.
                if fs_action.start_all {
                    self.start_file_sync(None);
                }
                if let Some(idx) = fs_action.start_single {
                    self.start_file_sync(Some(idx));
                }
                if fs_action.recheck {
                    self.filesync.start_check(false);
                }
                if fs_action.refresh {
                    self.filesync.start_refresh(false);
                }
                if let Some(max) = fs_action.list_max {
                    self.filesync.list_scroll =
                        (self.filesync.list_scroll + fs_action.scroll_delta).clamp(0.0, max);
                }

                // Advance the setup flow: Intro -> System Check.
                if cta_clicked && next_active {
                    self.wsa_step = 1;
                    self.start_scan();
                }
                // System Check CTA: BIOS dialog / enable features / Next.
                if cta_clicked && step1_cta_ready {
                    let info = self
                        .scan_result
                        .as_ref()
                        .map(|r| (r.bios_disabled, r.missing_features, r.missing));
                    if let Some((bios_disabled, missing_features, missing)) = info {
                        if bios_disabled {
                            self.open_bios_dialog();
                        } else if missing_features {
                            self.start_sys_enable(missing);
                        } else {
                            self.wsa_step = 2;
                            self.start_sys_check();
                        }
                    }
                }
                // Setup Your PC CTA: open the Install WSA page and start its
                // manifest/file check.
                if cta_clicked && step2_cta_ready {
                    self.open_install_page();
                }

                // Installer shortcut from Apps / Advanced Settings jumps to
                // the DSA Next Installer tab (intro flow, starting at step 0).
                if cta_clicked && installer_active {
                    self.update_page = false;
                    self.update_checking = false;
                    self.reset_setup_state();
                    self.wsa_step = 0;
                    self.set_section(AppSection::DsaNext);
                }

                // "Made with <heart> by MR CYBER" footer on every tab.
                paint_made_with_footer(
                    painter,
                    content_rect.center().x,
                    content_rect.bottom() - 60.0,
                    1.0,
                    sys_time,
                );
                // Keep the blinking footer heart animating continuously.
                ctx.request_repaint_after(Duration::from_millis(33));

                // 3b) Bottom floating macOS segmented pill for section navigation.
                // Width matches the 460 px requirements card ("Windows 10 or
                // Windows 11") so both cards share the same left/right edges.
                let seg_widths = [126.0_f32, 82.0_f32, 142.0_f32, 102.0_f32];
                let seg_h = 26.0_f32;
                let pad_x = 4.0_f32;
                let pad_y = 3.0_f32;
                let pill_w: f32 = seg_widths.iter().sum::<f32>() + pad_x * 2.0;
                let pill_h = seg_h + pad_y * 2.0;
                let pill_center = Pos2::new(content_rect.center().x, content_rect.bottom() - 28.0);
                let pill = Rect::from_center_size(pill_center, Vec2::new(pill_w, pill_h));
                let pill_cr = egui::CornerRadius::same(16);
                paint_glass(
                    painter,
                    pill,
                    pill_cr,
                    self.frost_for(pill, content_rect),
                    0x1C1C1E,
                    0.46,
                    1.0,
                    1.0,
                );
                // Sliding active-pill highlight: eases from the old segment
                // to the new one with the same tab-switch animation.
                {
                    let se = section_ease(self.section_t);
                    let seg_left = |i: usize| {
                        pill.left() + pad_x + seg_widths[..i].iter().sum::<f32>()
                    };
                    let i_from = AppSection::ALL
                        .iter()
                        .position(|s| *s == self.section_from)
                        .unwrap_or(0);
                    let i_to = AppSection::ALL
                        .iter()
                        .position(|s| *s == self.section)
                        .unwrap_or(0);
                    let hx = seg_left(i_from) + (seg_left(i_to) - seg_left(i_from)) * se;
                    let hw = seg_widths[i_from] + (seg_widths[i_to] - seg_widths[i_from]) * se;
                    let hi = Rect::from_min_size(
                        Pos2::new(hx, pill.top() + pad_y),
                        Vec2::new(hw, seg_h),
                    );
                    let hi_cr = egui::CornerRadius::same(13);
                    paint_glass(
                        painter,
                        hi,
                        hi_cr,
                        self.frost_for(hi, content_rect),
                        0xFFB95F,
                        0.24,
                        1.0,
                        0.0,
                    );
                }
                let mut sx = pill.left() + pad_x;
                for (idx, sec) in AppSection::ALL.iter().enumerate() {
                    let sw = seg_widths[idx];
                    let seg_rect = Rect::from_min_size(
                        Pos2::new(sx, pill.top() + pad_y),
                        Vec2::new(sw, seg_h),
                    );
                    sx += sw;
                    let resp = ui.interact(
                        seg_rect,
                        ui.id().with(("app-section-seg", idx)),
                        Sense::click(),
                    );
                    let active = *sec == self.section;
                    if !active && resp.hovered() {
                        painter.rect_filled(
                            seg_rect,
                            egui::CornerRadius::same(13),
                            rgba(0xFFFFFF, 0.06),
                        );
                    }
                    let txt_color = if active {
                        rgb(0xFFD599)
                    } else if resp.hovered() {
                        rgb(0xE0DCD6)
                    } else {
                        rgb(0x9A9691)
                    };
                    painter.text(
                        seg_rect.center(),
                        Align2::CENTER_CENTER,
                        sec.label(self.wsa_installed, self.update_page),
                        font(11.5, if active { Weight::SemiBold } else { Weight::Medium }),
                        txt_color,
                    );
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() && !dialog_open {
                        self.set_section(*sec);
                    }
                }

                // 4) Solid dark/black macOS title bar (no animation behind it).
                painter.rect_filled(bar, bar_cr, rgb(0x1C1C1E));
                painter.line_segment(
                    [
                        Pos2::new(bar.left() + WIN_RADIUS, bar.top() + 1.0),
                        Pos2::new(bar.right() - WIN_RADIUS, bar.top() + 1.0),
                    ],
                    Stroke::new(1.0_f32, rgba(0xFFFFFF, 0.08)),
                );
                painter.line_segment(
                    [
                        Pos2::new(bar.left() + 1.0, bar.bottom()),
                        Pos2::new(bar.right() - 1.0, bar.bottom()),
                    ],
                    Stroke::new(1.0_f32, rgb(0x0A0A0C)),
                );

                // 4b) macOS-style back button, left of the traffic lights —
                // every back operation in the app routes through here.
                let back_c = Pos2::new(bar.left() + 20.0, bar.center().y);
                let back_rect = Rect::from_center_size(back_c, Vec2::new(26.0, 26.0));
                let back_resp = ui.interact(back_rect, ui.id().with("win-back"), Sense::click());
                let can_back = !dialog_open
                    && ((self.cc_open_target && self.cc_page == CcPage::Themes)
                        || self.update_page
                        || (!self.wsa_installed && self.wsa_step > 0));
                let back_a = if !can_back {
                    0.42
                } else if back_resp.is_pointer_button_down_on() {
                    1.0
                } else if back_resp.hovered() {
                    0.90
                } else {
                    0.70
                };
                if can_back && back_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                painter.circle_filled(back_c, 9.5, with_alpha(rgba(0xFFFFFF, 0.10), back_a));
                painter.circle_stroke(
                    back_c,
                    9.5,
                    Stroke::new(0.6_f32, with_alpha(rgba(0xFFFFFF, 0.18), back_a)),
                );
                let back_chev = Stroke::new(1.6_f32, with_alpha(rgb(0xE8E8EA), back_a));
                painter.line_segment(
                    [back_c + Vec2::new(2.6, -4.6), back_c + Vec2::new(-1.6, 0.0)],
                    back_chev,
                );
                painter.line_segment(
                    [back_c + Vec2::new(-1.6, 0.0), back_c + Vec2::new(2.6, 4.6)],
                    back_chev,
                );
                if can_back && back_resp.clicked() {
                    if self.cc_open_target && self.cc_page == CcPage::Themes {
                        self.cc_page = CcPage::Main;
                        self.cc_boot_picker = false;
                        self.cc_age = 0.0;
                    } else if self.update_page {
                        // Leave the Update placeholder back to the current
                        // first-tab page (Installer flow or DSA Next).
                        self.update_page = false;
                        self.update_checking = false;
                    } else if !self.wsa_installed && self.wsa_step > 0 {
                        // Back walks the setup flow one step at a time:
                        // Install WSA -> Setup Your PC -> System Check -> Intro.
                        match self.wsa_step {
                            3 => {
                                // Install WSA -> Setup Your PC: drop the file
                                // manifest state so re-entering rescans.
                                self.wsa_step = 2;
                                self.filesync.reset();
                                self.clear_dialog();
                            }
                            2 => {
                                // Setup Your PC -> System Check: cancel the
                                // bypass worker, keep the completed system scan
                                // so the previous step is immediately usable.
                                self.wsa_step = 1;
                                self.reset_sys_check();
                                self.clear_dialog();
                                self.scan_checking = false;
                            }
                            _ => {
                                // System Check -> Intro: clear everything.
                                self.wsa_step = 0;
                                self.reset_setup_state();
                            }
                        }
                    }
                }

                // 5) Real macOS matte traffic lights (no glow/halo/pill).
                let controls: [(&str, Color32, Color32); 3] = [
                    ("win-close", Color32::from_rgb(0xFF, 0x5F, 0x57), Color32::from_rgb(0xD4, 0x40, 0x38)),
                    ("win-min", Color32::from_rgb(0xFE, 0xBC, 0x2E), Color32::from_rgb(0xCF, 0x95, 0x1C)),
                    ("win-max", Color32::from_rgb(0x28, 0xC8, 0x40), Color32::from_rgb(0x1B, 0x9F, 0x2E)),
                ];
                // Shifted right so the back button fits to their left.
                let first_x = bar.left() + 46.0;
                let dot_step = 20.0;
                let dot_r = 6.0;
                let mut hits: [Option<Rect>; 3] = [None, None, None];
                let mut resps = Vec::with_capacity(3);
                for (i, (name, _, _)) in controls.iter().enumerate() {
                    let center = Pos2::new(first_x + dot_step * i as f32, bar.center().y);
                    let hit = Rect::from_center_size(center, Vec2::new(18.0, 22.0));
                    resps.push(ui.interact(hit, ui.id().with(*name), Sense::click()));
                    hits[i] = Some(hit);
                }
                let group_hover = resps.iter().any(|r| r.hovered());

                for (i, (_, color, border_color)) in controls.iter().enumerate() {
                    let center = Pos2::new(first_x + dot_step * i as f32, bar.center().y);
                    let resp = &resps[i];
                    let fill = if resp.is_pointer_button_down_on() {
                        tint(*color, rgba(0x000000, 0.16))
                    } else {
                        *color
                    };
                    painter.circle_filled(center, dot_r, fill);
                    painter.circle_stroke(center, dot_r, Stroke::new(0.6_f32, *border_color));
                    if group_hover {
                        let glyph_color = rgba(0x000000, if resp.hovered() { 0.72 } else { 0.55 });
                        let glyph_stroke = Stroke::new(1.25_f32, glyph_color);
                        match i {
                            0 => {
                                let r = 2.5;
                                painter.line_segment(
                                    [center + Vec2::new(-r, -r), center + Vec2::new(r, r)],
                                    glyph_stroke,
                                );
                                painter.line_segment(
                                    [center + Vec2::new(-r, r), center + Vec2::new(r, -r)],
                                    glyph_stroke,
                                );
                            }
                            1 => {
                                let r = 3.0;
                                painter.line_segment(
                                    [center + Vec2::new(-r, 0.0), center + Vec2::new(r, 0.0)],
                                    glyph_stroke,
                                );
                            }
                            _ => {
                                let d = 2.5;
                                let top_right = vec![
                                    center + Vec2::new(-0.3, -d),
                                    center + Vec2::new(d, -d),
                                    center + Vec2::new(d, 0.3),
                                ];
                                let bot_left = vec![
                                    center + Vec2::new(0.3, d),
                                    center + Vec2::new(-d, d),
                                    center + Vec2::new(-d, -0.3),
                                ];
                                painter.add(egui::Shape::convex_polygon(
                                    top_right,
                                    glyph_color,
                                    Stroke::NONE,
                                ));
                                painter.add(egui::Shape::convex_polygon(
                                    bot_left,
                                    glyph_color,
                                    Stroke::NONE,
                                ));
                            }
                        }
                    }
                    if resp.clicked() && !dialog_open {
                        match i {
                            0 => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                            1 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                            _ => {}
                        }
                    }
                }

                // 6) Centered title in bundled Inter SemiBold with macOS tracking.
                let mut title_job = egui::text::LayoutJob::default();
                title_job.append(
                    APP_NAME,
                    0.0,
                    egui::TextFormat {
                        font_id: font(13.0, Weight::SemiBold),
                        color: rgb(0xE8E8EA),
                        extra_letter_spacing: -0.15,
                        ..Default::default()
                    },
                );
                let title_galley = painter.layout_job(title_job);
                let title_pos = Pos2::new(
                    (rect.center().x - title_galley.size().x * 0.5).round(),
                    (bar.center().y - title_galley.size().y * 0.5).round(),
                );
                painter.galley(title_pos, title_galley, rgb(0xE8E8EA));

                // 6b) macOS-style Update button left of the Settings gear.
                // Clicking swaps the label to "Checking Update..." and shows
                // the placeholder DSA Next Update page. Always visible even
                // while Auto Update runs in the background. Its pill width
                // hugs the icon + current label.
                {
                    let update_enabled = self.wsa_installed;
                    let update_label = if self.update_checking && update_enabled {
                        "Checking Update..."
                    } else {
                        "Update"
                    };
                    let update_font = font(11.0, Weight::Medium);
                    let update_text_w = painter
                        .layout_no_wrap(
                            update_label.to_owned(),
                            update_font.clone(),
                            Color32::WHITE,
                        )
                        .size()
                        .x;
                    let update_w = (update_text_w + 37.0).max(70.0);
                    let update_right = bar.right() - 44.0;
                    let update_rect = Rect::from_min_max(
                        Pos2::new(update_right - update_w, bar.center().y - 12.0),
                        Pos2::new(update_right, bar.center().y + 12.0),
                    );
                    let update_resp =
                        ui.interact(update_rect, ui.id().with("win-update"), Sense::click());
                    let update_active = update_enabled && self.update_page;
                    let update_hover = update_enabled && update_resp.hovered();
                    let update_accent = if self.glass_menu {
                        rgb(0xD5D8E0)
                    } else {
                        rgb(0xFFB95F)
                    };
                    if update_active || update_hover {
                        painter.rect_filled(
                            update_rect,
                            egui::CornerRadius::same(7),
                            if update_active {
                                with_alpha(update_accent, 0.16)
                            } else {
                                rgba(0xFFFFFF, 0.08)
                            },
                        );
                        if update_active {
                            painter.rect_stroke(
                                update_rect,
                                egui::CornerRadius::same(7),
                                Stroke::new(1.0_f32, with_alpha(update_accent, 0.35)),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                    let update_color = if !update_enabled {
                        rgba(0xA8A4A0, 0.42)
                    } else if update_active {
                        update_accent
                    } else if update_hover {
                        rgb(0xE8E8EA)
                    } else {
                        rgb(0xA8A4A0)
                    };
                    let update_phase = if update_enabled && self.update_checking {
                        ctx.request_repaint_after(Duration::from_millis(16));
                        let t = ctx.input(|i| i.time);
                        Some((t * 1.15).rem_euclid(1.0) as f32)
                    } else {
                        None
                    };
                    paint_update_icon(
                        painter,
                        Pos2::new(update_rect.left() + 16.0, update_rect.center().y),
                        5.3,
                        update_color,
                        update_phase,
                    );
                    glass_text(
                        painter,
                        Pos2::new(update_rect.left() + 27.0, update_rect.center().y),
                        Align2::LEFT_CENTER,
                        update_label,
                        update_font,
                        update_color,
                        1.0,
                    );
                    if update_hover {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if update_resp.clicked() && !dialog_open {
                        self.toggle_update_page();
                    }
                }

                // 7) Right-side vector Settings gear button (opens Control Center).
                let gear_center = Pos2::new(bar.right() - 22.0, bar.center().y);
                let gear_rect = Rect::from_center_size(gear_center, Vec2::new(28.0, 26.0));
                let gear_resp = ui.interact(gear_rect, ui.id().with("win-settings-gear"), Sense::click());
                let gear_active = self.cc_open_target;
                let gear_accent = if self.glass_menu {
                    rgb(0xD5D8E0)
                } else {
                    rgb(0xFFB95F)
                };
                if gear_active || gear_resp.hovered() {
                    painter.rect_filled(
                        gear_rect,
                        egui::CornerRadius::same(7),
                        if gear_active {
                            with_alpha(gear_accent, 0.16)
                        } else {
                            rgba(0xFFFFFF, 0.08)
                        },
                    );
                    if gear_active {
                        painter.rect_stroke(
                            gear_rect,
                            egui::CornerRadius::same(7),
                            Stroke::new(1.0_f32, with_alpha(gear_accent, 0.35)),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                let gear_color = if gear_active {
                    gear_accent
                } else if gear_resp.hovered() {
                    rgb(0xE8E8EA)
                } else {
                    rgb(0xA8A4A0)
                };
                paint_gear_icon(
                    painter,
                    gear_center,
                    7.2,
                    self.cc_open * (PI * 0.25),
                    gear_color,
                );
                if gear_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if gear_resp.clicked() && !dialog_open {
                    self.cc_open_target = !self.cc_open_target;
                    if self.cc_open_target {
                        // Re-discover videos dropped into assets\wallpaper.
                        self.rescan_wallpapers(ctx);
                    } else {
                        self.cc_page = CcPage::Main;
                        self.cc_boot_picker = false;
                    }
                }

                // 7b) Liquid Glass macOS Control Center popover, materialized
                // with the researched spring "bento" anchored at the gear.
                let mut cc_rect: Option<Rect> = None;
                if self.cc_open > 0.001 && !dialog_open {
                    let a_raw = self.cc_open;
                    let a = a_raw.clamp(0.0, 1.0);
                    let alpha = 1.0 - (1.0 - a).powi(3);
                    let s = 0.86 + 0.14 * a_raw.clamp(0.0, 1.05);
                    let off = Vec2::new(0.0, -8.0 * (1.0 - a));
                    let panel_w = 256.0_f32;
                    let main_h = 268.0_f32;
                    let themes_h = 413.0_f32;
                    let panel_h = main_h + (themes_h - main_h) * self.cc_sub;
                    let panel_base = Rect::from_min_size(
                        Pos2::new(rect.right() - panel_w - 10.0, bar.bottom() + 8.0),
                        Vec2::new(panel_w, panel_h),
                    );
                    let map = |r: Rect| scale_about(r, gear_center, s, off);
                    let map_p = |p: Pos2| gear_center + (p - gear_center) * s + off;
                    let panel = map(panel_base);
                    cc_rect = Some(panel);

                    // No popover layer may ever paint outside the rounded
                    // window card (the old glass sheen spilled past corners).
                    // `with_clip_rect` returns an owned Painter — re-bind it
                    // as a reference so every downstream call keeps taking
                    // `&Painter`.
                    let painter = &painter.with_clip_rect(rect);

                    // Light 10% dim over the content while the panel is up.
                    painter.rect_filled(
                        content_rect,
                        egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: WIN_RADIUS as u8,
                            se: WIN_RADIUS as u8,
                        },
                        with_alpha(rgba(0x0E0E14, 0.10), a),
                    );

                    // Soft floating Control Center drop shadow.
                    for (spread, dy, sa) in [(14.0, 9.0, 0.15), (7.0, 5.0, 0.19), (2.5, 2.0, 0.25)] {
                        painter.rect_filled(
                            panel.expand(spread).translate(Vec2::new(0.0, dy)),
                            egui::CornerRadius::same((16.0 + spread * 0.5) as u8),
                            with_alpha(rgba(0x000000, sa), alpha),
                        );
                    }

                    // Page content — and every hit-test inside it — stays
                    // clipped to the popover card itself.
                    ui.set_clip_rect(panel);
                    let painter = &painter.with_clip_rect(panel);

                    // Settings card: flat near-black by default; when the
                    // "Glass in Settings" option is ON the whole popover
                    // uses a neutral glassic pane (no honey tint).
                    let panel_cr = egui::CornerRadius::same(16);
                    if self.glass_menu {
                        paint_glass(
                            painter,
                            panel,
                            panel_cr,
                            self.frost_for(panel, content_rect),
                            0x18181B,
                            0.48,
                            alpha,
                            1.0,
                        );
                    } else {
                        painter.rect_filled(
                            panel,
                            panel_cr,
                            with_alpha(rgba(0x18181B, 0.95), alpha),
                        );
                        painter.rect_stroke(
                            panel,
                            panel_cr,
                            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.10), alpha)),
                            egui::StrokeKind::Inside,
                        );
                    }

                    // The fixed-height main page scrolls under the wheel;
                    // sub-pages (Themes) size to their own content instead.
                    if self.cc_page == CcPage::Main {
                        let over_panel = ctx
                            .input(|i| i.pointer.hover_pos())
                            .is_some_and(|p| panel.contains(p));
                        if over_panel {
                            // Positive delta moves content down → scroll back.
                            let dy = ctx.input(|i| i.smooth_scroll_delta.y);
                            if dy != 0.0 {
                                self.cc_scroll = (self.cc_scroll - dy).clamp(0.0, self.cc_max);
                            }
                        }
                    }

                    // Render either Main Settings or Themes sub-page with cross-fade.
                    if self.cc_sub < 0.5 {
                        let pa = alpha * (1.0 - self.cc_sub * 2.0).clamp(0.0, 1.0);
                        let inner_x = panel_base.left() + 12.0;
                        let inner_w = panel_base.width() - 24.0;
                        let tile_cr = egui::CornerRadius::same(11);
                        let acc = settings_menu_accent(self.anim_style, self.glass_menu);
                        // Fixed-height page: rows scroll beneath the wheel.
                        self.cc_scroll = self.cc_scroll.min(self.cc_max);
                        let mut y = panel_base.top() + 10.0 - self.cc_scroll;

                        // Row 0 — header
                        let g0 = tile_grow(self.cc_age, 0).clamp(0.0, 1.0);
                        glass_text(
                            painter,
                            map_p(Pos2::new(inner_x + 2.0, y + 11.0)),
                            Align2::LEFT_CENTER,
                            "Settings",
                            font(12.5, Weight::SemiBold),
                            rgb(0xE8E8EA),
                            pa * g0,
                        );
                        painter.text(
                            map_p(Pos2::new(panel_base.right() - 14.0, y + 11.0)),
                            Align2::RIGHT_CENTER,
                            "v1.2",
                            font(10.5, Weight::Medium),
                            with_alpha(rgb(0x9A9691), pa * g0),
                        );
                        y += 32.0;

                        // Row 1 — connectivity module: Cursor / Pulse / Theme.
                        let g1 = tile_grow(self.cc_age, 1).clamp(0.0, 1.0);
                        let conn = Rect::from_min_size(
                            Pos2::new(inner_x, y),
                            Vec2::new(inner_w, 46.0),
                        );
                        let conn_g = grow_rect(conn, g1);
                        let conn_r = map(conn_g);
                        paint_glass_tile(
                            painter,
                            conn_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(conn_r, content_rect),
                            pa * g1,
                        );
                        let cell_w = (inner_w - 16.0) / 3.0;
                        for idx in 0..3 {
                            let cell = Rect::from_min_size(
                                Pos2::new(
                                    conn_g.left() + 8.0 + cell_w * idx as f32,
                                    conn_g.top() + 5.0,
                                ),
                                Vec2::new(cell_w, 36.0),
                            );
                            let cell_r = map(cell);
                            let resp = ui.interact(
                                cell_r,
                                ui.id().with(("cc-cell", idx)),
                                Sense::click(),
                            );
                            let (on, name): (bool, String) = match idx {
                                0 => (self.cursor_follow, "Cursor".to_string()),
                                1 => (self.pulse_enabled, "Pulse".to_string()),
                                _ => {
                                    // Applied theme: live/PNG wallpaper clip name
                                    // while a clip is active, else manual theme.
                                    let name = if self.live_on {
                                        self.wallpapers
                                            .get(self.wall_sel)
                                            .and_then(|p| p.file_stem())
                                            .and_then(|s| s.to_str())
                                            .map(|s| truncate_label(s, 10))
                                            .unwrap_or_else(|| "Live Wall…".to_string())
                                    } else {
                                        truncate_label(self.anim_style.label(), 10)
                                    };
                                    (true, name)
                                }
                            };
                            let cell_a = pa * g1;
                            if resp.hovered() {
                                painter.rect_filled(
                                    cell_r,
                                    egui::CornerRadius::same(8),
                                    with_alpha(rgba(0xFFFFFF, 0.07), cell_a),
                                );
                            }
                            if resp.hovered() && cell_a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() && cell_a > 0.5 {
                                match idx {
                                    0 => self.cursor_follow = !self.cursor_follow,
                                    1 => self.pulse_enabled = !self.pulse_enabled,
                                    _ => {
                                        self.cc_boot_picker = false;
                                        self.cc_page = CcPage::Themes;
                                        self.cc_age = 0.0;
                                    }
                                }
                            }
                            let icon_col = with_alpha(if on { acc } else { rgb(0x8A8783) }, cell_a);
                            let c_c = Pos2::new(cell.center().x, cell.top() + 13.0);
                            match idx {
                                0 => paint_icon_crosshair(painter, map_p(c_c), 5.0, icon_col),
                                1 => paint_icon_wave(painter, map_p(c_c), 5.6, icon_col),
                                _ => paint_icon_theme(painter, map_p(c_c), 5.2, icon_col),
                            }
                            glass_text(
                                painter,
                                map_p(Pos2::new(cell.center().x, cell.top() + 29.0)),
                                Align2::CENTER_CENTER,
                                &name,
                                font(9.5, Weight::SemiBold),
                                if on { rgb(0xEDE6DD) } else { rgb(0x8A8783) },
                                cell_a,
                            );
                        }
                        y += 54.0;

                        // Row 2 — Intensity capsule slider with sun glyph.
                        let g2 = tile_grow(self.cc_age, 2).clamp(0.0, 1.0);
                        let int_r = map(grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 50.0)),
                            g2,
                        ));
                        paint_glass_tile(
                            painter,
                            int_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(int_r, content_rect),
                            pa * g2,
                        );
                        let int_txt = format!("{}%", (self.intensity * 100.0).round() as i32);
                        paint_cc_slider(
                            ui,
                            "cc-intensity",
                            int_r,
                            "Intensity",
                            &int_txt,
                            &mut self.intensity,
                            0.0,
                            1.50,
                            pa * g2,
                            SliderIcon::Sun,
                        );
                        y += 58.0;

                        // Row 3 — Speed capsule slider with speedometer glyph.
                        let g3 = tile_grow(self.cc_age, 3).clamp(0.0, 1.0);
                        let spd_r = map(grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 50.0)),
                            g3,
                        ));
                        paint_glass_tile(
                            painter,
                            spd_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(spd_r, content_rect),
                            pa * g3,
                        );
                        let spd_txt = format!("{:.1}x", self.speed);
                        paint_cc_slider(
                            ui,
                            "cc-speed",
                            spd_r,
                            "Speed",
                            &spd_txt,
                            &mut self.speed,
                            0.25,
                            2.50,
                            pa * g3,
                            SliderIcon::Speed,
                        );
                        y += 58.0;

                        // Row 4 — Now Playing tile for the live wallpaper.
                        let g4 = tile_grow(self.cc_age, 4).clamp(0.0, 1.0);
                        let np_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g4,
                        );
                        let np_r = map(np_g);
                        let np_a = pa * g4;
                        paint_glass_tile(
                            painter,
                            np_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(np_r, content_rect),
                            np_a,
                        );
                        let np_resp = ui.interact(np_r, ui.id().with("cc-now-playing"), Sense::click());
                        if np_resp.hovered() && np_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if np_resp.clicked() && np_a > 0.5 {
                            self.cc_boot_picker = false;
                            self.cc_page = CcPage::Themes;
                            self.cc_age = 0.0;
                        }
                        let (title, sub) = if !self.live_on {
                            (
                                self.anim_style.label().to_string(),
                                "Backdrop theme".to_string(),
                            )
                        } else {
                            match self
                                .wallpapers
                                .get(self.wall_sel)
                                .and_then(|p| p.file_stem())
                                .and_then(|s| s.to_str())
                            {
                                Some(stem) => (
                                    truncate_label(stem, 18),
                                    if self.live.tex.is_some() {
                                        "Live wallpaper".to_string()
                                    } else {
                                        "Loading…".to_string()
                                    },
                                ),
                                None => (
                                    self.anim_style.label().to_string(),
                                    "Drop videos in assets/wallpaper".to_string(),
                                ),
                            }
                        };
                        let icon_c = Pos2::new(np_g.left() + 22.0, np_g.center().y);
                        painter.circle_filled(
                            map_p(icon_c),
                            13.0,
                            with_alpha(acc, 0.22 * np_a),
                        );
                        paint_icon_play(painter, map_p(icon_c), 7.5, with_alpha(acc, np_a));
                        glass_text(
                            painter,
                            map_p(Pos2::new(np_g.left() + 42.0, np_g.center().y - 7.0)),
                            Align2::LEFT_CENTER,
                            &title,
                            font(11.5, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            np_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(np_g.left() + 42.0, np_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            &sub,
                            font(10.0, Weight::Regular),
                            rgb(0x9A9691),
                            np_a,
                        );

                        // Row 5 — Auto theme changing: toggle switch, with
                        // the adjustable interval right below it.
                        y += 54.0;
                        let g5 = tile_grow(self.cc_age, 5).clamp(0.0, 1.0);
                        let at_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g5,
                        );
                        let at_r = map(at_g);
                        let at_a = pa * g5;
                        paint_glass_tile(
                            painter,
                            at_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(at_r, content_rect),
                            at_a,
                        );
                        let at_resp =
                            ui.interact(at_r, ui.id().with("cc-auto-theme"), Sense::click());
                        if at_resp.hovered() && at_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if at_resp.clicked() && at_a > 0.5 {
                            self.auto_theme = !self.auto_theme;
                            self.auto_timer = 0.0;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(at_g.left() + 12.0, at_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Auto Theme",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            at_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(at_g.left() + 12.0, at_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            "Random theme on a timer",
                            font(9.5, Weight::Regular),
                            if self.auto_theme {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            at_a,
                        );
                        // macOS-style switch at the right edge.
                        let sw = Rect::from_center_size(
                            Pos2::new(at_g.right() - 27.0, at_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let sw_r = map(sw);
                        painter.rect_filled(
                            sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.auto_theme {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                at_a,
                            ),
                        );
                        let knob_x = if self.auto_theme {
                            sw_r.right() - 11.0
                        } else {
                            sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(knob_x, sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), at_a),
                        );

                        if self.auto_theme {
                            y += 54.0;
                            let g6 = tile_grow(self.cc_age, 6).clamp(0.0, 1.0);
                            let iv_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 50.0),
                                ),
                                g6,
                            );
                            let iv_r = map(iv_g);
                            paint_glass_tile(
                                painter,
                                iv_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(iv_r, content_rect),
                                pa * g6,
                            );
                            let iv_txt = if self.auto_interval < 60.0 {
                                format!("{}s", self.auto_interval.round() as i32)
                            } else {
                                format!("{:.1}m", self.auto_interval / 60.0)
                            };
                            paint_cc_slider(
                                ui,
                                "cc-auto-interval",
                                iv_r,
                                "Every",
                                &iv_txt,
                                &mut self.auto_interval,
                                15.0,
                                600.0,
                                pa * g6,
                                SliderIcon::Speed,
                            );
                        }

                        // Row 7 — Live Wallpaper: ON plays the video clip;
                        // OFF shows the clip's PNG preview (no decoder/CPU).
                        y += 54.0;
                        let g7 = tile_grow(self.cc_age, 7).clamp(0.0, 1.0);
                        let si_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g7,
                        );
                        let si_r = map(si_g);
                        let si_a = pa * g7;
                        paint_glass_tile(
                            painter,
                            si_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(si_r, content_rect),
                            si_a,
                        );
                        let si_resp =
                            ui.interact(si_r, ui.id().with("cc-still-image"), Sense::click());
                        if si_resp.hovered() && si_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if si_resp.clicked() && si_a > 0.5 {
                            self.still_image = !self.still_image;
                            self.apply_wallpaper(ctx);
                        }
                        let live_video = !self.still_image;
                        glass_text(
                            painter,
                            map_p(Pos2::new(si_g.left() + 12.0, si_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Live Wallpaper",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            si_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(si_g.left() + 12.0, si_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            if live_video {
                                "Live video wallpaper"
                            } else {
                                "PNG picture only — saves CPU & RAM"
                            },
                            font(9.5, Weight::Regular),
                            if live_video {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            si_a,
                        );
                        // macOS-style switch at the right edge.
                        let si_sw = Rect::from_center_size(
                            Pos2::new(si_g.right() - 27.0, si_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let si_sw_r = map(si_sw);
                        painter.rect_filled(
                            si_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if live_video {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                si_a,
                            ),
                        );
                        let si_knob_x = if live_video {
                            si_sw_r.right() - 11.0
                        } else {
                            si_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(si_knob_x, si_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), si_a),
                        );

                        // Row 8 — Boot Animation: placeholder card replicating
                        // the backdrop-theme / now-playing wallpaper tile.
                        y += 54.0;
                        let g8 = tile_grow(self.cc_age, 8).clamp(0.0, 1.0);
                        let ba_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g8,
                        );
                        let ba_r = map(ba_g);
                        let ba_a = pa * g8;
                        paint_glass_tile(
                            painter,
                            ba_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(ba_r, content_rect),
                            ba_a,
                        );
                        let ba_resp = ui.interact(
                            ba_r,
                            ui.id().with("cc-boot-animation-row"),
                            Sense::click(),
                        );
                        if ba_resp.hovered() && ba_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if ba_resp.clicked() && ba_a > 0.5 {
                            // Open the same sub-page as Themes, but in Boot
                            // Animation mode for WSA client.exe's boot theme.
                            self.cc_boot_picker = true;
                            self.cc_page = CcPage::Themes;
                            self.cc_age = 0.0;
                        }
                        let boot_sub = if self.auto_boot_animation {
                            "Random on a timer".to_string()
                        } else if self.boot_live_on {
                            self.wallpapers
                                .get(self.boot_wall_sel)
                                .and_then(|p| p.file_name())
                                .and_then(|n| n.to_str())
                                .unwrap_or("lanterns-dusk.mp4")
                                .to_string()
                        } else {
                            format!("{} boot animation", self.boot_theme.label())
                        };
                        let ba_icon_c = Pos2::new(ba_g.left() + 22.0, ba_g.center().y);
                        painter.circle_filled(
                            map_p(ba_icon_c),
                            13.0,
                            with_alpha(acc, 0.22 * ba_a),
                        );
                        paint_icon_play(painter, map_p(ba_icon_c), 7.5, with_alpha(acc, ba_a));
                        glass_text(
                            painter,
                            map_p(Pos2::new(ba_g.left() + 42.0, ba_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Boot Animation",
                            font(11.5, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            ba_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(ba_g.left() + 42.0, ba_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            &boot_sub,
                            font(10.0, Weight::Regular),
                            rgb(0x9A9691),
                            ba_a,
                        );

                        // Row 9 — Auto Boot Animation: toggle switch placeholder
                        // matching the Auto Theme row.
                        y += 54.0;
                        let g9 = tile_grow(self.cc_age, 9).clamp(0.0, 1.0);
                        let aba_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g9,
                        );
                        let aba_r = map(aba_g);
                        let aba_a = pa * g9;
                        paint_glass_tile(
                            painter,
                            aba_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(aba_r, content_rect),
                            aba_a,
                        );
                        let aba_resp = ui.interact(
                            aba_r,
                            ui.id().with("cc-auto-boot-animation"),
                            Sense::click(),
                        );
                        if aba_resp.hovered() && aba_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if aba_resp.clicked() && aba_a > 0.5 {
                            self.auto_boot_animation = !self.auto_boot_animation;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(aba_g.left() + 12.0, aba_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Auto Boot Animation",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            aba_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(aba_g.left() + 12.0, aba_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            "Random boot animation on a timer",
                            font(9.5, Weight::Regular),
                            if self.auto_boot_animation {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            aba_a,
                        );
                        let aba_sw = Rect::from_center_size(
                            Pos2::new(aba_g.right() - 27.0, aba_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let aba_sw_r = map(aba_sw);
                        painter.rect_filled(
                            aba_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.auto_boot_animation {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                aba_a,
                            ),
                        );
                        let aba_knob_x = if self.auto_boot_animation {
                            aba_sw_r.right() - 11.0
                        } else {
                            aba_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(aba_knob_x, aba_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), aba_a),
                        );

                        // Auto Boot Animation interval (mirrors the Auto Theme
                        // interval slider) — read by WSA client.exe as
                        // AutoBootInterval for its boot rotation timer.
                        if self.auto_boot_animation {
                            y += 54.0;
                            let g_boot_iv = tile_grow(self.cc_age, 10).clamp(0.0, 1.0);
                            let biv_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 50.0),
                                ),
                                g_boot_iv,
                            );
                            let biv_r = map(biv_g);
                            paint_glass_tile(
                                painter,
                                biv_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(biv_r, content_rect),
                                pa * g_boot_iv,
                            );
                            let biv_txt = if self.auto_boot_interval < 60.0 {
                                format!("{}s", self.auto_boot_interval.round() as i32)
                            } else {
                                format!("{:.1}m", self.auto_boot_interval / 60.0)
                            };
                            paint_cc_slider(
                                ui,
                                "cc-auto-boot-interval",
                                biv_r,
                                "Every",
                                &biv_txt,
                                &mut self.auto_boot_interval,
                                5.0,
                                600.0,
                                pa * g_boot_iv,
                                SliderIcon::Speed,
                            );
                        }

                        // Row 10 — Live Booting Animation: toggle switch
                        // placeholder matching the Live Wallpaper row.
                        y += 54.0;
                        let g10 = tile_grow(self.cc_age, 10).clamp(0.0, 1.0);
                        let lba_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g10,
                        );
                        let lba_r = map(lba_g);
                        let lba_a = pa * g10;
                        paint_glass_tile(
                            painter,
                            lba_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(lba_r, content_rect),
                            lba_a,
                        );
                        let lba_resp = ui.interact(
                            lba_r,
                            ui.id().with("cc-live-boot-animation"),
                            Sense::click(),
                        );
                        if lba_resp.hovered() && lba_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if lba_resp.clicked() && lba_a > 0.5 {
                            self.live_boot_animation = !self.live_boot_animation;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(lba_g.left() + 12.0, lba_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Live Booting Animation",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            lba_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(lba_g.left() + 12.0, lba_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            if self.live_boot_animation {
                                "Live booting animation enabled"
                            } else {
                                "Static booting animation"
                            },
                            font(9.5, Weight::Regular),
                            if self.live_boot_animation {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            lba_a,
                        );
                        let lba_sw = Rect::from_center_size(
                            Pos2::new(lba_g.right() - 27.0, lba_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let lba_sw_r = map(lba_sw);
                        painter.rect_filled(
                            lba_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.live_boot_animation {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                lba_a,
                            ),
                        );
                        let lba_knob_x = if self.live_boot_animation {
                            lba_sw_r.right() - 11.0
                        } else {
                            lba_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(lba_knob_x, lba_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), lba_a),
                        );

                        // Row 11 — Glass Effect: global Liquid-Glass strength
                        // (drives every glassic card/button/pill via a global).
                        y += 54.0;
                        let g11 = tile_grow(self.cc_age, 11).clamp(0.0, 1.0);
                        let gl_r = map(grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 50.0)),
                            g11,
                        ));
                        paint_glass_tile(
                            painter,
                            gl_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(gl_r, content_rect),
                            pa * g11,
                        );
                        let gl_txt = format!("{:.0}%", self.glass_level * 100.0);
                        paint_cc_slider(
                            ui,
                            "cc-glass-level",
                            gl_r,
                            "Glass Effect",
                            &gl_txt,
                            &mut self.glass_level,
                            0.0,
                            2.0,
                            pa * g11,
                            SliderIcon::Sun,
                        );
                        glass_set_level(self.glass_level);
                        y += 58.0;

                        // Row 12 — Apply the glassic effect to this settings
                        // menu as well (off = classic flat black panel).
                        let g12 = tile_grow(self.cc_age, 12).clamp(0.0, 1.0);
                        let gm_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g12,
                        );
                        let gm_r = map(gm_g);
                        let gm_a = pa * g12;
                        paint_glass_tile(
                            painter,
                            gm_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(gm_r, content_rect),
                            gm_a,
                        );
                        let gm_resp =
                            ui.interact(gm_r, ui.id().with("cc-glass-menu"), Sense::click());
                        if gm_resp.hovered() && gm_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if gm_resp.clicked() && gm_a > 0.5 {
                            self.glass_menu = !self.glass_menu;
                            GLASS_MENU_ON.store(self.glass_menu, Ordering::Relaxed);
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(gm_g.left() + 12.0, gm_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Glass in Settings",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            gm_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(gm_g.left() + 12.0, gm_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            "Glass effect on this menu",
                            font(9.5, Weight::Regular),
                            if self.glass_menu {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            gm_a,
                        );
                        let gm_sw = Rect::from_center_size(
                            Pos2::new(gm_g.right() - 27.0, gm_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let gm_sw_r = map(gm_sw);
                        painter.rect_filled(
                            gm_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.glass_menu {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                gm_a,
                            ),
                        );
                        let gm_knob_x = if self.glass_menu {
                            gm_sw_r.right() - 11.0
                        } else {
                            gm_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(gm_knob_x, gm_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), gm_a),
                        );

                        // Row 13 - Show me update: WSA client.exe checks for
                        // updates in the background and shows an embedded
                        // prompt in its Texture View (never auto-applies).
                        // Toggling only persists `ShowMeUpdate`; it never
                        // navigates to an update section.
                        y += 54.0;
                        let g_smu = tile_grow(self.cc_age, 13).clamp(0.0, 1.0);
                        let smu_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g_smu,
                        );
                        let smu_r = map(smu_g);
                        let smu_a = pa * g_smu;
                        paint_glass_tile(
                            painter,
                            smu_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(smu_r, content_rect),
                            smu_a,
                        );
                        let smu_resp = ui.interact(
                            smu_r,
                            ui.id().with("cc-show-me-update"),
                            Sense::click(),
                        );
                        if smu_resp.hovered() && smu_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if smu_resp.clicked() && smu_a > 0.5 {
                            self.show_me_update = !self.show_me_update;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(smu_g.left() + 12.0, smu_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Show me update",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            smu_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(smu_g.left() + 12.0, smu_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            if self.show_me_update {
                                "DSA Next shows update prompt"
                            } else {
                                "DSA Next does not show update prompt"
                            },
                            font(9.5, Weight::Regular),
                            if self.show_me_update {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            smu_a,
                        );
                        let smu_sw = Rect::from_center_size(
                            Pos2::new(smu_g.right() - 24.0, smu_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let smu_sw_r = map(smu_sw);
                        painter.rect_filled(
                            smu_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.show_me_update {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                smu_a,
                            ),
                        );
                        let smu_knob_x = if self.show_me_update {
                            smu_sw_r.right() - 11.0
                        } else {
                            smu_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(smu_knob_x, smu_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), smu_a),
                        );

                        // Row 14 - Auto Update: keep DSA Next updated in the
                        // background; the title-bar Update button stays visible.
                        y += 54.0;
                        let g13 = tile_grow(self.cc_age, 14).clamp(0.0, 1.0);
                        let au_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g13,
                        );
                        let au_r = map(au_g);
                        let au_a = pa * g13;
                        paint_glass_tile(
                            painter,
                            au_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(au_r, content_rect),
                            au_a,
                        );
                        let au_resp =
                            ui.interact(au_r, ui.id().with("cc-auto-update"), Sense::click());
                        if au_resp.hovered() && au_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if au_resp.clicked() && au_a > 0.5 {
                            self.auto_update = !self.auto_update;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(au_g.left() + 12.0, au_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Auto Update",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            au_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(au_g.left() + 12.0, au_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            if self.auto_update {
                                "Background updates enabled"
                            } else {
                                "Update manually from title bar"
                            },
                            font(9.5, Weight::Regular),
                            if self.auto_update {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            au_a,
                        );
                        let au_sw = Rect::from_center_size(
                            Pos2::new(au_g.right() - 24.0, au_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let au_sw_r = map(au_sw);
                        painter.rect_filled(
                            au_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.auto_update {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                au_a,
                            ),
                        );
                        let au_knob_x = if self.auto_update {
                            au_sw_r.right() - 11.0
                        } else {
                            au_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(au_knob_x, au_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), au_a),
                        );

                        if self.auto_update {
                            // Row 15 - manual Check Update option, shown only
                            // while Auto Update is enabled.
                            y += 54.0;
                            let g14 = tile_grow(self.cc_age, 15).clamp(0.0, 1.0);
                            let cu_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 46.0),
                                ),
                                g14,
                            );
                            let cu_r = map(cu_g);
                            let cu_a = pa * g14;
                            let cu_enabled = self.wsa_installed;
                            paint_glass_tile(
                                painter,
                                cu_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(cu_r, content_rect),
                                cu_a,
                            );
                            let cu_resp =
                                ui.interact(cu_r, ui.id().with("cc-check-update"), Sense::click());
                            if cu_resp.hovered() && cu_enabled && cu_a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if cu_resp.clicked() && cu_a > 0.5 {
                                self.toggle_update_page();
                            }
                            let cu_ink = if cu_enabled {
                                rgb(0xEDE6DD)
                            } else {
                                rgba(0xA8A4A0, 0.55)
                            };
                            let cu_sub = if cu_enabled {
                                rgb(0xC9C5BF)
                            } else {
                                rgba(0xA8A4A0, 0.40)
                            };
                            glass_text(
                                painter,
                                map_p(Pos2::new(cu_g.left() + 12.0, cu_g.center().y - 6.0)),
                                Align2::LEFT_CENTER,
                                "Check Update",
                                font(11.0, Weight::SemiBold),
                                cu_ink,
                                cu_a,
                            );
                            glass_text(
                                painter,
                                map_p(Pos2::new(cu_g.left() + 12.0, cu_g.center().y + 8.0)),
                                Align2::LEFT_CENTER,
                                if cu_enabled {
                                    "Check for updates manually now"
                                } else {
                                    "Install DSA Next first"
                                },
                                font(9.5, Weight::Regular),
                                cu_sub,
                                cu_a,
                            );
                            let cu_btn = map(Rect::from_center_size(
                                Pos2::new(cu_g.right() - 34.0, cu_g.center().y),
                                Vec2::new(52.0, 24.0),
                            ));
                            painter.rect_filled(
                                cu_btn,
                                egui::CornerRadius::same(8),
                                with_alpha(
                                    with_alpha(acc, if cu_enabled { 0.18 } else { 0.07 }),
                                    cu_a,
                                ),
                            );
                            painter.rect_stroke(
                                cu_btn,
                                egui::CornerRadius::same(8),
                                Stroke::new(
                                    1.0_f32,
                                    with_alpha(
                                        with_alpha(acc, if cu_enabled { 0.45 } else { 0.18 }),
                                        cu_a,
                                    ),
                                ),
                                egui::StrokeKind::Inside,
                            );
                            glass_text(
                                painter,
                                cu_btn.center(),
                                Align2::CENTER_CENTER,
                                "Check",
                                font(9.8, Weight::SemiBold),
                                if cu_enabled {
                                    acc
                                } else {
                                    with_alpha(acc, 0.45)
                                },
                                cu_a,
                            );
                        }

                        // Row 16 - Auto Fix: periodically download only
                        // missing or signature-invalid manifest files (never
                        // version updates).
                        y += 54.0;
                        let g15 = tile_grow(self.cc_age, 16).clamp(0.0, 1.0);
                        let af_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g15,
                        );
                        let af_r = map(af_g);
                        let af_a = pa * g15;
                        paint_glass_tile(
                            painter,
                            af_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(af_r, content_rect),
                            af_a,
                        );
                        let af_resp =
                            ui.interact(af_r, ui.id().with("cc-auto-fix"), Sense::click());
                        if af_resp.hovered() && af_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if af_resp.clicked() && af_a > 0.5 {
                            self.auto_fix = !self.auto_fix;
                            if self.auto_fix {
                                // Repair already-missing/invalid files right
                                // away; later checks are change-triggered.
                                self.filesync.auto_fix = true;
                                self.filesync.wsa_installed = self.wsa_installed;
                                let _ = self.filesync.start_local_check(true);
                            }
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(af_g.left() + 12.0, af_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Auto Fix",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            af_a,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(af_g.left() + 12.0, af_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            if !self.wsa_installed {
                                "Install DSA Next first"
                            } else if self.auto_fix {
                                "Missing & invalid files repair automatically"
                            } else {
                                "Manual missing/invalid-file repair"
                            },
                            font(9.5, Weight::Regular),
                            if self.auto_fix {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            af_a,
                        );
                        let af_sw = Rect::from_center_size(
                            Pos2::new(af_g.right() - 24.0, af_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let af_sw_r = map(af_sw);
                        painter.rect_filled(
                            af_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.auto_fix {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                af_a,
                            ),
                        );
                        let af_knob_x = if self.auto_fix {
                            af_sw_r.right() - 11.0
                        } else {
                            af_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(af_knob_x, af_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), af_a),
                        );

                        if self.auto_fix {
                            // Row 17 - change-watch cadence, shown right
                            // below the toggle like the old Auto Fix slider.
                            // Full scans still only run when files change.
                            y += 54.0;
                            let g16 = tile_grow(self.cc_age, 17).clamp(0.0, 1.0);
                            let afi_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 50.0),
                                ),
                                g16,
                            );
                            let afi_r = map(afi_g);
                            paint_glass_tile(
                                painter,
                                afi_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(afi_r, content_rect),
                                pa * g16,
                            );
                            let afi_txt = if self.auto_fix_interval < 1.0 {
                                format!("{}ms", (self.auto_fix_interval * 1000.0).round() as i32)
                            } else {
                                format!("{:.1}s", self.auto_fix_interval)
                            };
                            paint_cc_slider(
                                ui,
                                "cc-auto-fix-interval",
                                afi_r,
                                "Check Every",
                                &afi_txt,
                                &mut self.auto_fix_interval,
                                0.25,
                                5.0,
                                pa * g16,
                                SliderIcon::Speed,
                            );
                        }

                        // Row 18 - Auto Cleanup: delete `.bak` update
                        // backups after the selected interval.
                        y += 54.0;
                        let g17 = tile_grow(self.cc_age, 18).clamp(0.0, 1.0);
                        let ac_g = grow_rect(
                            Rect::from_min_size(Pos2::new(inner_x, y), Vec2::new(inner_w, 46.0)),
                            g17,
                        );
                        let ac_r = map(ac_g);
                        let ac_a = pa * g17;
                        paint_glass_tile(
                            painter,
                            ac_r,
                            tile_cr,
                            content_rect,
                            self.frost_for(ac_r, content_rect),
                            ac_a,
                        );
                        let ac_resp =
                            ui.interact(ac_r, ui.id().with("cc-auto-cleanup"), Sense::click());
                        if ac_resp.hovered() && ac_a > 0.5 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if ac_resp.clicked() && ac_a > 0.5 {
                            self.auto_cleanup = !self.auto_cleanup;
                            self.backup_cleanup_last = Instant::now();
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(ac_g.left() + 12.0, ac_g.center().y - 6.0)),
                            Align2::LEFT_CENTER,
                            "Auto Cleanup",
                            font(11.0, Weight::SemiBold),
                            rgb(0xEDE6DD),
                            ac_a,
                        );
                        let ac_sub = if self.auto_cleanup {
                            match cleanup_interval_index(self.auto_cleanup_interval) {
                                0 => "Delete .bak backups after 5 min",
                                1 => "Delete .bak backups after 10 min",
                                2 => "Delete .bak backups after 15 min",
                                _ => "Delete .bak backups after 1 hour",
                            }
                        } else {
                            "Manual .bak backup cleanup"
                        };
                        glass_text(
                            painter,
                            map_p(Pos2::new(ac_g.left() + 12.0, ac_g.center().y + 8.0)),
                            Align2::LEFT_CENTER,
                            ac_sub,
                            font(9.5, Weight::Regular),
                            if self.auto_cleanup {
                                rgb(0xC9C5BF)
                            } else {
                                rgb(0x8A8783)
                            },
                            ac_a,
                        );
                        let ac_sw = Rect::from_center_size(
                            Pos2::new(ac_g.right() - 24.0, ac_g.center().y),
                            Vec2::new(38.0, 22.0),
                        );
                        let ac_sw_r = map(ac_sw);
                        painter.rect_filled(
                            ac_sw_r,
                            egui::CornerRadius::same(11),
                            with_alpha(
                                if self.auto_cleanup {
                                    with_alpha(acc, 0.95)
                                } else {
                                    rgba(0x55555C, 0.90)
                                },
                                ac_a,
                            ),
                        );
                        let ac_knob_x = if self.auto_cleanup {
                            ac_sw_r.right() - 11.0
                        } else {
                            ac_sw_r.left() + 11.0
                        };
                        painter.circle_filled(
                            Pos2::new(ac_knob_x, ac_sw_r.center().y),
                            8.5,
                            with_alpha(rgb(0xF5F2EE), ac_a),
                        );

                        if self.auto_cleanup {
                            // Row 19 - Auto Cleanup interval slider
                            // (5 / 10 / 15 minutes or 1 hour).
                            y += 54.0;
                            let g18 = tile_grow(self.cc_age, 19).clamp(0.0, 1.0);
                            let aci_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 50.0),
                                ),
                                g18,
                            );
                            let aci_r = map(aci_g);
                            paint_glass_tile(
                                painter,
                                aci_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(aci_r, content_rect),
                                pa * g18,
                            );
                            let mut idx = cleanup_interval_index(self.auto_cleanup_interval) as f32;
                            let aci_txt = cleanup_interval_label(self.auto_cleanup_interval);
                            paint_cc_slider(
                                ui,
                                "cc-auto-cleanup-interval",
                                aci_r,
                                "Cleanup After",
                                aci_txt,
                                &mut idx,
                                0.0,
                                3.0,
                                pa * g18,
                                SliderIcon::Speed,
                            );
                            let snapped = idx.round().clamp(0.0, 3.0) as usize;
                            self.auto_cleanup_interval = CLEANUP_INTERVAL_MINUTES[snapped];
                        } else {
                            // Row 19 - Manual Cleanup button: immediately
                            // delete every `.bak` update backup.
                            y += 54.0;
                            let g18 = tile_grow(self.cc_age, 19).clamp(0.0, 1.0);
                            let acm_g = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, y),
                                    Vec2::new(inner_w, 46.0),
                                ),
                                g18,
                            );
                            let acm_r = map(acm_g);
                            let acm_a = pa * g18;
                            paint_glass_tile(
                                painter,
                                acm_r,
                                tile_cr,
                                content_rect,
                                self.frost_for(acm_r, content_rect),
                                acm_a,
                            );
                            let acm_resp = ui.interact(
                                acm_r,
                                ui.id().with("cc-manual-cleanup"),
                                Sense::click(),
                            );
                            if acm_resp.hovered() && acm_a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if acm_resp.clicked() && acm_a > 0.5 {
                                let deleted = self.filesync.cleanup_backup_files(None);
                                if deleted > 0 {
                                    self.show_toast(&format!(
                                        "Cleaned {} backup file(s)",
                                        deleted
                                    ));
                                } else {
                                    self.show_toast("No .bak backup files found");
                                }
                            }
                            glass_text(
                                painter,
                                map_p(Pos2::new(acm_g.left() + 12.0, acm_g.center().y - 6.0)),
                                Align2::LEFT_CENTER,
                                "Manual Cleanup",
                                font(11.0, Weight::SemiBold),
                                rgb(0xEDE6DD),
                                acm_a,
                            );
                            glass_text(
                                painter,
                                map_p(Pos2::new(acm_g.left() + 12.0, acm_g.center().y + 8.0)),
                                Align2::LEFT_CENTER,
                                "Delete all .bak backup files now",
                                font(9.5, Weight::Regular),
                                rgb(0xC9C5BF),
                                acm_a,
                            );
                            let acm_btn = map(Rect::from_center_size(
                                Pos2::new(acm_g.right() - 36.0, acm_g.center().y),
                                Vec2::new(56.0, 24.0),
                            ));
                            painter.rect_filled(
                                acm_btn,
                                egui::CornerRadius::same(8),
                                with_alpha(with_alpha(acc, 0.18), acm_a),
                            );
                            painter.rect_stroke(
                                acm_btn,
                                egui::CornerRadius::same(8),
                                Stroke::new(
                                    1.0_f32,
                                    with_alpha(with_alpha(acc, 0.45), acm_a),
                                ),
                                egui::StrokeKind::Inside,
                            );
                            glass_text(
                                painter,
                                acm_btn.center(),
                                Align2::CENTER_CENTER,
                                "Clean",
                                font(9.8, Weight::SemiBold),
                                acc,
                                acm_a,
                            );
                        }

                        // Scroll range of the fixed-height main page.
                        let content_bottom = y + 46.0;
                        self.cc_max =
                            (content_bottom + self.cc_scroll + 10.0 - panel_base.top() - main_h)
                                .max(0.0);
                    } else {
                        let pa = alpha * ((self.cc_sub - 0.5) * 2.0).clamp(0.0, 1.0);
                        let inner_x = panel_base.left() + 12.0;
                        let inner_w = panel_base.width() - 24.0;
                        let top = panel_base.top();
                        let col_w = (inner_w - 8.0) * 0.5;
                        let boot_picker = self.cc_boot_picker;
                        let picker_title = if boot_picker { "Boot Animation" } else { "Themes" };
                        let acc = if boot_picker {
                            rgb(0x66D4FF)
                        } else {
                            self.anim_style.accent()
                        };

                        // Row 0 — in-page back chip + "Themes" header.
                        let g0 = tile_grow(self.cc_age, 0).clamp(0.0, 1.0);
                        let back_a = pa * g0;
                        let back_c = Pos2::new(inner_x + 12.0, top + 22.0);
                        let back_p = map_p(back_c);
                        let back_r = map(Rect::from_center_size(
                            back_c,
                            Vec2::new(22.0, 22.0),
                        ));
                        let back_resp =
                            ui.interact(back_r, ui.id().with("cc-themes-back"), Sense::click());
                        let back_hover = back_resp.hovered() && back_a > 0.5;
                        if back_hover {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        paint_glass(
                            painter,
                            back_r,
                            egui::CornerRadius::same(10),
                            None,
                            0x2A2A2E,
                            if back_hover { 0.80 } else { 0.55 },
                            back_a,
                            0.0,
                        );
                        let back_st = Stroke::new(
                            1.5_f32,
                            with_alpha(
                                if back_hover { rgb(0xFFFFFF) } else { rgb(0xD8D4CE) },
                                back_a,
                            ),
                        );
                        painter.line_segment(
                            [back_p + Vec2::new(2.2, -3.6), back_p + Vec2::new(-1.2, 0.0)],
                            back_st,
                        );
                        painter.line_segment(
                            [back_p + Vec2::new(-1.2, 0.0), back_p + Vec2::new(2.2, 3.6)],
                            back_st,
                        );
                        if back_resp.clicked() && back_a > 0.5 {
                            self.cc_boot_picker = false;
                            self.cc_page = CcPage::Main;
                            self.cc_age = 0.0;
                        }
                        glass_text(
                            painter,
                            map_p(Pos2::new(inner_x + 30.0, top + 22.0)),
                            Align2::LEFT_CENTER,
                            picker_title,
                            font(12.5, Weight::SemiBold),
                            rgb(0xC9C5BF),
                            back_a,
                        );

                        // Row 1 — preview strip (h54): the live video plays
                        // here while it is the active theme, else the comb
                        // backdrop of the currently selected manual theme.
                        let g1 = tile_grow(self.cc_age, 1).clamp(0.0, 1.0);
                        let strip = map(grow_rect(
                            Rect::from_min_size(
                                Pos2::new(inner_x, top + 38.0),
                                Vec2::new(inner_w, 54.0),
                            ),
                            g1,
                        ));
                        let strip_cr = egui::CornerRadius::same(11);
                        if boot_picker {
                            if self.boot_live_on {
                                painter.rect_filled(
                                    strip,
                                    strip_cr,
                                    with_alpha(rgba(0x10131A, 0.94), pa * g1),
                                );
                                let clip_name = self
                                    .wallpapers
                                    .get(self.boot_wall_sel)
                                    .and_then(|p| p.file_name())
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("lanterns-dusk.mp4");
                                paint_icon_play(
                                    painter,
                                    Pos2::new(strip.left() + 22.0, strip.center().y),
                                    6.5,
                                    with_alpha(rgb(0x66D4FF), pa * g1),
                                );
                                glass_text(
                                    painter,
                                    Pos2::new(strip.left() + 40.0, strip.center().y),
                                    Align2::LEFT_CENTER,
                                    clip_name,
                                    font(12.0, Weight::SemiBold),
                                    rgb(0xF5F2EE),
                                    pa * g1,
                                );
                            } else {
                                let mut pv = comb_from_palette(
                                    self.boot_theme,
                                    &pal,
                                    origin,
                                    self.intensity,
                                    self.speed,
                                    self.pulse_enabled,
                                );
                                pv.bottom_radius = 0.0;
                                self.preview.paint_round(ui, strip, pv, strip_cr);
                            }
                        } else if self.live_on && self.live.tex.is_some() {
                            self.live.paint_rounded(painter, strip, strip_cr);
                        } else {
                            let mut pv = comb_from_palette(
                                self.anim_style,
                                &pal,
                                origin,
                                self.intensity,
                                self.speed,
                                self.pulse_enabled,
                            );
                            pv.bottom_radius = 0.0;
                            self.preview.paint_round(ui, strip, pv, strip_cr);
                        }
                        painter.rect_stroke(
                            strip,
                            strip_cr,
                            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.16), pa * g1)),
                            egui::StrokeKind::Inside,
                        );

                        // Column headers.
                        let g2 = tile_grow(self.cc_age, 2).clamp(0.0, 1.0);
                        let head_y = top + 101.0;
                        glass_text(
                            painter,
                            map_p(Pos2::new(inner_x, head_y)),
                            Align2::LEFT_CENTER,
                            picker_title,
                            font(10.0, Weight::SemiBold),
                            rgb(0x9A9691),
                            pa * g2,
                        );
                        glass_text(
                            painter,
                            map_p(Pos2::new(inner_x + col_w + 8.0, head_y)),
                            Align2::LEFT_CENTER,
                            "Clips",
                            font(10.0, Weight::SemiBold),
                            rgb(0x9A9691),
                            pa * g2,
                        );

                        // Left column — backdrop themes (row stagger 2 + idx/2).
                        for (idx, mode) in AnimStyle::ALL.iter().enumerate() {
                            let g = tile_grow(self.cc_age, 2 + idx / 2).clamp(0.0, 1.0);
                            let gb = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, top + 110.0 + 21.0 * idx as f32),
                                    Vec2::new(col_w, 18.0),
                                ),
                                g,
                            );
                            let row = map(gb);
                            let resp = ui.interact(
                                row,
                                ui.id().with(("cc-theme-row", idx)),
                                Sense::click(),
                            );
                            let a = pa * g;
                            let active = if boot_picker {
                                !self.boot_live_on && *mode == self.boot_theme
                            } else {
                                !self.live_on && *mode == self.anim_style
                            };
                            let row_cr = egui::CornerRadius::same(7);
                            let mode_acc = mode.accent();
                            if active {
                                painter.rect_filled(row, row_cr, with_alpha(mode_acc, 0.20 * a));
                                painter.rect_stroke(
                                    row,
                                    row_cr,
                                    Stroke::new(1.0_f32, with_alpha(mode_acc, 0.45 * a)),
                                    egui::StrokeKind::Inside,
                                );
                            } else if resp.hovered() {
                                painter.rect_filled(
                                    row,
                                    row_cr,
                                    with_alpha(rgba(0xFFFFFF, 0.07), a),
                                );
                            }
                            painter.circle_filled(
                                map_p(Pos2::new(gb.left() + 12.0, gb.center().y)),
                                3.6,
                                with_alpha(mode_acc, if active { a } else { 0.72 * a }),
                            );
                            glass_text(
                                painter,
                                map_p(Pos2::new(gb.left() + 22.0, gb.center().y)),
                                Align2::LEFT_CENTER,
                                mode.label(),
                                font(
                                    10.5,
                                    if active { Weight::SemiBold } else { Weight::Medium },
                                ),
                                if active { rgb(0xF5F2EE) } else { rgb(0xC2BEB8) },
                                a,
                            );
                            if active {
                                let ck = map_p(Pos2::new(gb.right() - 12.0, gb.center().y));
                                let st = Stroke::new(1.6_f32, with_alpha(mode_acc, a));
                                painter.line_segment(
                                    [ck + Vec2::new(-4.0, 0.5), ck + Vec2::new(-1.0, 3.5)],
                                    st,
                                );
                                painter.line_segment(
                                    [ck + Vec2::new(-1.0, 3.5), ck + Vec2::new(4.5, -3.5)],
                                    st,
                                );
                            }
                            if resp.hovered() && a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() && a > 0.5 {
                                if boot_picker {
                                    // Boot Animation selection for WSA client.exe.
                                    self.boot_theme = *mode;
                                    self.boot_live_on = false;
                                } else {
                                    self.anim_style = *mode;
                                    self.live_on = false;
                                    self.apply_wallpaper(ctx);
                                }
                            }
                        }

                        // Left column tail — the live video wallpaper is a
                        // theme row too, sitting below every manual theme.
                        let li = AnimStyle::ALL.len();
                        let has_clips = !self.wallpapers.is_empty();
                        {
                            let g = tile_grow(self.cc_age, 2 + (li + 1) / 2).clamp(0.0, 1.0);
                            let gb = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(inner_x, top + 110.0 + 21.0 * li as f32),
                                    Vec2::new(col_w, 18.0),
                                ),
                                g,
                            );
                            let row = map(gb);
                            let resp = ui.interact(
                                row,
                                ui.id().with("cc-live-theme-row"),
                                Sense::click(),
                            );
                            let a = pa * g;
                            let live_acc = rgb(0x66D4FF);
                            let active = if boot_picker {
                                self.boot_live_on && has_clips
                            } else {
                                self.live_on && has_clips
                            };
                            let row_cr = egui::CornerRadius::same(7);
                            if active {
                                painter.rect_filled(row, row_cr, with_alpha(live_acc, 0.20 * a));
                                painter.rect_stroke(
                                    row,
                                    row_cr,
                                    Stroke::new(1.0_f32, with_alpha(live_acc, 0.45 * a)),
                                    egui::StrokeKind::Inside,
                                );
                            } else if resp.hovered() {
                                painter.rect_filled(
                                    row,
                                    row_cr,
                                    with_alpha(rgba(0xFFFFFF, 0.07), a),
                                );
                            }
                            paint_icon_play(
                                painter,
                                map_p(Pos2::new(gb.left() + 12.0, gb.center().y)),
                                4.6,
                                with_alpha(live_acc, if active { a } else { 0.72 * a }),
                            );
                            glass_text(
                                painter,
                                map_p(Pos2::new(gb.left() + 22.0, gb.center().y)),
                                Align2::LEFT_CENTER,
                                "Live Wallpaper",
                                font(
                                    10.5,
                                    if active { Weight::SemiBold } else { Weight::Medium },
                                ),
                                if active { rgb(0xF5F2EE) } else { rgb(0xC2BEB8) },
                                a,
                            );
                            if active {
                                let ck = map_p(Pos2::new(gb.right() - 12.0, gb.center().y));
                                let st = Stroke::new(1.6_f32, with_alpha(live_acc, a));
                                painter.line_segment(
                                    [ck + Vec2::new(-4.0, 0.5), ck + Vec2::new(-1.0, 3.5)],
                                    st,
                                );
                                painter.line_segment(
                                    [ck + Vec2::new(-1.0, 3.5), ck + Vec2::new(4.5, -3.5)],
                                    st,
                                );
                            }
                            if resp.hovered() && a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() && a > 0.5 && has_clips {
                                if boot_picker {
                                    self.boot_live_on = true;
                                } else {
                                    self.live_on = true;
                                    self.apply_wallpaper(ctx);
                                }
                            }
                        }

                        // Right column — discovered wallpaper videos (clips
                        // for the Live Wallpaper theme above).
                        if self.wallpapers.is_empty() {
                            glass_text(
                                painter,
                                map_p(Pos2::new(
                                    inner_x + col_w + 8.0 + col_w * 0.5,
                                    top + 161.0,
                                )),
                                Align2::CENTER_CENTER,
                                "No videos found\nDrop .mp4 files into\nassets\\wallpaper",
                                font(10.0, Weight::Medium),
                                rgb(0x8A8783),
                                pa * g2,
                            );
                        }
                        let mut pick: Option<usize> = None;
                        for (idx, path) in self.wallpapers.iter().enumerate().take(14) {
                            let g = tile_grow(self.cc_age, 2 + idx / 2).clamp(0.0, 1.0);
                            let gb = grow_rect(
                                Rect::from_min_size(
                                    Pos2::new(
                                        inner_x + col_w + 8.0,
                                        top + 110.0 + 21.0 * idx as f32,
                                    ),
                                    Vec2::new(col_w, 18.0),
                                ),
                                g,
                            );
                            let row = map(gb);
                            let resp = ui.interact(
                                row,
                                ui.id().with(("cc-wall-row", idx)),
                                Sense::click(),
                            );
                            let a = pa * g;
                            let active = if boot_picker {
                                idx == self.boot_wall_sel && self.boot_live_on
                            } else {
                                idx == self.wall_sel && self.live_on
                            };
                            let row_cr = egui::CornerRadius::same(7);
                            if active {
                                painter.rect_filled(row, row_cr, with_alpha(acc, 0.20 * a));
                                painter.rect_stroke(
                                    row,
                                    row_cr,
                                    Stroke::new(1.0_f32, with_alpha(acc, 0.45 * a)),
                                    egui::StrokeKind::Inside,
                                );
                            } else if resp.hovered() {
                                painter.rect_filled(
                                    row,
                                    row_cr,
                                    with_alpha(rgba(0xFFFFFF, 0.07), a),
                                );
                            }
                            let stem = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("video");
                            glass_text(
                                painter,
                                map_p(Pos2::new(gb.left() + 12.0, gb.center().y)),
                                Align2::LEFT_CENTER,
                                &truncate_label(stem, 13),
                                font(
                                    10.5,
                                    if active { Weight::SemiBold } else { Weight::Medium },
                                ),
                                if active { rgb(0xF5F2EE) } else { rgb(0xC2BEB8) },
                                a,
                            );
                            if active {
                                let ck = map_p(Pos2::new(gb.right() - 12.0, gb.center().y));
                                let st = Stroke::new(1.6_f32, with_alpha(acc, a));
                                painter.line_segment(
                                    [ck + Vec2::new(-4.0, 0.5), ck + Vec2::new(-1.0, 3.5)],
                                    st,
                                );
                                painter.line_segment(
                                    [ck + Vec2::new(-1.0, 3.5), ck + Vec2::new(4.5, -3.5)],
                                    st,
                                );
                            }
                            if resp.hovered() && a > 0.5 {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() && a > 0.5 {
                                pick = Some(idx);
                            }
                        }
                        if let Some(i) = pick {
                            if boot_picker {
                                self.boot_wall_sel = i;
                                self.boot_live_on = true;
                            } else {
                                self.wall_sel = i;
                                self.live_on = true;
                                self.apply_wallpaper(ctx);
                            }
                        }
                    }
                }

                // --- title bar input: click / drag & click-outside close ------
                let press = ctx.input(|i| {
                    if i.pointer.primary_pressed() {
                        i.pointer.interact_pos()
                    } else {
                        None
                    }
                });
                if !dialog_open {
                    if let Some(p) = press {
                        let over_gear = gear_rect.contains(p);
                        let over_cc = cc_rect.is_some_and(|r| r.contains(p));
                        if self.cc_open_target && !over_gear && !over_cc {
                            self.cc_open_target = false;
                            self.cc_page = CcPage::Main;
                            self.cc_boot_picker = false;
                        }
                        let over_control = hits.iter().any(|h| h.is_some_and(|r| r.contains(p)))
                            || over_gear;
                        if bar.contains(p) && !over_control {
                            let now = Instant::now();
                            let double = self.last_bar_press.is_some_and(|(t, pos)| {
                                now.duration_since(t).as_millis() < 400
                                    && (pos - p).length() < 6.0
                            });
                            self.last_bar_press = Some((now, p));
                            if double {
                                self.last_bar_press = None;
                            }
                        } else {
                            self.last_bar_press = None;
                        }
                    }
                    if ctx.input(|i| i.pointer.primary_down()) {
                        if let Some((_, start)) = self.last_bar_press {
                            if let Some(cur) = ctx.input(|i| i.pointer.interact_pos()) {
                                if (cur - start).length() > 4.0 {
                                    self.last_bar_press = None;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                                }
                            }
                        }
                    }
                } else {
                    self.last_bar_press = None;
                }

                // 8) Clean macOS dark window outline (subtle outer + inner hairline).
                painter.rect_stroke(
                    rect,
                    win_cr,
                    Stroke::new(1.0_f32, rgba(0x000000, 0.55)),
                    egui::StrokeKind::Inside,
                );
                painter.rect_stroke(
                    rect.shrink(1.0),
                    egui::CornerRadius::same((WIN_RADIUS - 1.0) as u8),
                    Stroke::new(1.0_f32, rgba(0xFFFFFF, 0.11)),
                    egui::StrokeKind::Inside,
                );

                // 9) Modal Tahoe-glass dialogs above the whole app window.
                if self.dialog != DialogKind::None {
                    let dlg = self.dialog;
                    let dlg_t = self.dialog_t;
                    let countdown = self.restart_countdown;
                    let fired = self.restart_fired;
                    let frost_dlg = |r: Rect| self.frost_for(r, content_rect);
                    let action = paint_wsa_dialog(
                        ui, painter, rect, win_cr, dlg, dlg_t, countdown, fired, &frost_dlg,
                    );
                    match action {
                        DialogAction::None => {}
                        DialogAction::RestartLater => {
                            self.dialog = DialogKind::None;
                            self.dialog_t = 0.0;
                            self.restart_countdown = None;
                            self.restart_fired = false;
                        }
                        DialogAction::RestartNow => {
                            if self.restart_countdown.is_none() {
                                runonce::register();
                                self.restart_countdown = Some(5.0);
                                self.restart_fired = false;
                            }
                        }
                        DialogAction::BiosClose => {
                            // Same one-time RunOnce resume entry as Restart Now,
                            // but no automatic shutdown — user enters BIOS.
                            runonce::register();
                            self.dialog = DialogKind::None;
                            self.dialog_t = 0.0;
                        }
                    }
                }
                // 10) Transient glass toast (e.g. "Install DSA Next first").
                if let Some((msg, until)) = self.toast.as_ref() {
                    let remaining = until
                        .saturating_duration_since(Instant::now())
                        .as_secs_f32();
                    let elapsed = 2.4 - remaining;
                    let fade_in = (elapsed / 0.14).clamp(0.0, 1.0);
                    let fade_out = (remaining / 0.32).clamp(0.0, 1.0);
                    let ta = fade_in.min(fade_out);
                    if ta > 0.001 {
                        let galley = painter.layout_no_wrap(
                            msg.clone(),
                            font(11.5, Weight::SemiBold),
                            rgb(0xF2EFEA),
                        );
                        let w = (galley.size().x + 34.0).max(120.0);
                        let h = 36.0;
                        let tc = Pos2::new(
                            content_rect.center().x,
                            content_rect.bottom() - 34.0 + (1.0 - fade_in) * 8.0,
                        );
                        let card = Rect::from_center_size(tc, Vec2::new(w, h));
                        let toast_p = painter.with_clip_rect(rect);
                        for (spread, dy, sa) in [(8.0_f32, 5.0_f32, 0.16_f32), (3.0, 2.5, 0.22)] {
                            toast_p.rect_filled(
                                card.expand(spread).translate(Vec2::new(0.0, dy)),
                                egui::CornerRadius::same((h * 0.5 + spread * 0.45) as u8),
                                with_alpha(rgba(0x000000, sa), ta),
                            );
                        }
                        let tcr = egui::CornerRadius::same((h * 0.5) as u8);
                        let toast_frost = self.frost_for(card, content_rect);
                        paint_glass(&toast_p, card, tcr, toast_frost, 0x1A1816, 0.78, ta, 1.0);
                        toast_p.rect_stroke(
                            card,
                            tcr,
                            Stroke::new(1.0_f32, with_alpha(rgba(0xFFFFFF, 0.20), ta)),
                            egui::StrokeKind::Inside,
                        );
                        let pos = card.center() - galley.size() * 0.5;
                        toast_p.galley_with_override_text_color(
                            pos,
                            galley,
                            with_alpha(rgb(0xF2EFEA), ta),
                        );
                    }
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            });

        // Clicks in the transparent shadow/corner area pass through to the
        // window underneath, just like WSA client.exe's frameless window.
        self.update_mouse_passthrough(ctx, visible_rect);

        // Real DSA settings front end embedded in the original Hive shell:
        // DSA Next tab = General + Device identity; Apps tab = Apps page only;
        // Advanced Settings tab = separate nav card + page card; About tab
        // hosts the DSA Settings About details.
        let settings_tab = self.wsa_installed
            && match self.section {
                AppSection::DsaNext => !self.update_page,
                AppSection::Apps | AppSection::AdvancedSettings => true,
                AppSection::About => false,
            };
        if settings_tab {
            let full = visible_rect.unwrap_or_else(|| {
                Rect::from_min_size(Pos2::ZERO, Vec2::new(WIN_W, WIN_H))
            });
            let content = Rect::from_min_max(
                Pos2::new(full.left(), full.top() + BAR_H),
                full.max,
            );
            let panel = dsa_settings_panel_rect(content);
            self.settings.paint_embedded(ctx, panel, self.section);
        } else if self.section == AppSection::About && self.section_t >= 0.999 {
            let full = visible_rect.unwrap_or_else(|| {
                Rect::from_min_size(Pos2::ZERO, Vec2::new(WIN_W, WIN_H))
            });
            let content = Rect::from_min_max(
                Pos2::new(full.left(), full.top() + BAR_H),
                full.max,
            );
            let body_left = content.center().x - 218.0;
            let body_right = content.center().x + 218.0;
            let details = Rect::from_min_max(
                Pos2::new(body_left + 14.0, content.top() + 132.0 + 136.0),
                Pos2::new(body_right - 14.0, content.top() + 132.0 + 156.0),
            );
            self.settings.paint_about_tab(ctx, details);
        }

        // Keep frames flowing while a manifest check or file sync is running.
        if matches!(
            self.filesync.phase,
            filesync::Phase::Checking | filesync::Phase::Syncing
        ) {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        // Persist every setting in the registry (debounced ~350 ms so
        // dragging a slider doesn't hammer the hive).
        let cur = self.snapshot();
        let save_now = Instant::now();
        if cur != self.saved_settings {
            match self.save_pending_since {
                Some(t) if save_now.saturating_duration_since(t) >= Duration::from_millis(350) => {
                    persist::save(&cur);
                    self.saved_settings = cur;
                    self.save_pending_since = None;
                }
                Some(_) => {
                    ctx.request_repaint_after(Duration::from_millis(380));
                }
                None => {
                    self.save_pending_since = Some(save_now);
                    ctx.request_repaint_after(Duration::from_millis(380));
                }
            }
        } else {
            self.save_pending_since = None;
        }
    }

    /// Last-chance flush if the window closes inside the debounce window.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let cur = self.snapshot();
        if cur != self.saved_settings {
            persist::save(&cur);
            self.saved_settings = cur;
        }
    }
}

/// Apply the Intensity slider's contrast + saturation look to straight RGBA
/// picture pixels (same formula as the video decoder's frame shaping).
fn shape_picture_rgba(rgba: &[u8], intensity: f32) -> Vec<u8> {
    let ii = intensity.clamp(0.0, 1.5);
    let contrast = 0.55 + 0.45 * ii;
    let sat = 0.40 + 0.60 * ii;
    let shaped = (contrast - 1.0).abs() > 0.002 || (sat - 1.0).abs() > 0.002;
    let mut out = rgba.to_vec();
    if !shaped {
        return out;
    }
    for px in out.chunks_exact_mut(4) {
        let (rf, gf, bf) = (px[0] as f32, px[1] as f32, px[2] as f32);
        let lum = 0.299 * rf + 0.587 * gf + 0.114 * bf;
        let sr = (lum + (rf - lum) * sat - 128.0) * contrast + 128.0;
        let sg = (lum + (gf - lum) * sat - 128.0) * contrast + 128.0;
        let sb = (lum + (bf - lum) * sat - 128.0) * contrast + 128.0;
        px[0] = sr.clamp(0.0, 255.0) as u8;
        px[1] = sg.clamp(0.0, 255.0) as u8;
        px[2] = sb.clamp(0.0, 255.0) as u8;
    }
    out
}

// Decodes PNG bytes to raw RGBA (8-bit, straight alpha).
fn decode_png_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0u8; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    let pixels = &buffer[..info.buffer_size()];
    let mut rgba = Vec::with_capacity((info.width * info.height * 4) as usize);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(pixels),
        png::ColorType::Rgb => {
            for px in pixels.chunks_exact(3) {
                rgba.extend_from_slice(px);
                rgba.push(255);
            }
        }
        png::ColorType::Grayscale => {
            for &g in pixels {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for px in pixels.chunks_exact(2) {
                rgba.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
        }
        png::ColorType::Indexed => return None,
    }
    Some((info.width, info.height, rgba))
}

// Decodes the shared assets\icon.png to raw RGBA for the window icon.
fn load_icon_rgba() -> Option<(u32, u32, Vec<u8>)> {
    decode_png_rgba(&asset_bytes("icon.png")?)
}

/// Decodes assets\icon.png once for the intro's glassic app tile: flood-fills
/// the white studio background from the border to transparent, feathers the
/// edge and crops to the artwork's bounding box.
fn load_icon_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let (w, h, mut rgba) = load_icon_rgba()?;
    let (wu, hu) = (w as usize, h as usize);
    let n = wu * hu;
    let white = |i: usize, rgba: &[u8]| {
        let o = i * 4;
        rgba[o] > 236 && rgba[o + 1] > 236 && rgba[o + 2] > 236
    };
    let mut bg = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    for x in 0..wu {
        for y in [0usize, hu - 1] {
            let i = y * wu + x;
            if !bg[i] && white(i, &rgba) {
                bg[i] = true;
                stack.push(i);
            }
        }
    }
    for y in 0..hu {
        for x in [0usize, wu - 1] {
            let i = y * wu + x;
            if !bg[i] && white(i, &rgba) {
                bg[i] = true;
                stack.push(i);
            }
        }
    }
    while let Some(i) = stack.pop() {
        let x = i % wu;
        let y = i / wu;
        let mut nb = [usize::MAX; 4];
        let mut k = 0;
        if x > 0 {
            nb[k] = i - 1;
            k += 1;
        }
        if x + 1 < wu {
            nb[k] = i + 1;
            k += 1;
        }
        if y > 0 {
            nb[k] = i - wu;
            k += 1;
        }
        if y + 1 < hu {
            nb[k] = i + wu;
            k += 1;
        }
        for &j in &nb[..k] {
            if !bg[j] && white(j, &rgba) {
                bg[j] = true;
                stack.push(j);
            }
        }
    }
    for i in 0..n {
        if bg[i] {
            rgba[i * 4 + 3] = 0;
        }
    }
    // Feather the anti-aliased white fringe next to the cleared background.
    for y in 1..hu.saturating_sub(1) {
        for x in 1..wu.saturating_sub(1) {
            let i = y * wu + x;
            if bg[i] {
                continue;
            }
            if bg[i - 1] || bg[i + 1] || bg[i - wu] || bg[i + wu] {
                let o = i * 4;
                let m = rgba[o].min(rgba[o + 1]).min(rgba[o + 2]);
                if m > 185 {
                    let f = ((255 - m) as f32 / 70.0).clamp(0.0, 1.0);
                    rgba[o + 3] = (rgba[o + 3] as f32 * f) as u8;
                }
            }
        }
    }
    // Crop to the artwork's bounding box.
    let (mut x0, mut y0, mut x1, mut y1) = (wu, hu, 0usize, 0usize);
    for y in 0..hu {
        for x in 0..wu {
            let o = (y * wu + x) * 4;
            if rgba[o + 3] > 8 {
                if x < x0 {
                    x0 = x;
                }
                if y < y0 {
                    y0 = y;
                }
                if x > x1 {
                    x1 = x;
                }
                if y > y1 {
                    y1 = y;
                }
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let cw = x1 - x0 + 1;
    let ch = y1 - y0 + 1;
    let mut cropped = Vec::with_capacity(cw * ch * 4);
    for y in y0..=y1 {
        let start = (y * wu + x0) * 4;
        cropped.extend_from_slice(&rgba[start..start + cw * 4]);
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([cw, ch], &cropped);
    Some(ctx.load_texture("dsa-next-icon", image, egui::TextureOptions::LINEAR))
}

/// Decodes one of the About link PNGs from the shared assets folder into an
/// egui texture. `as_white` turns the black GitHub mark into a white one
/// (keeping alpha) so it reads cleanly on the dark glass pill.
fn load_link_icon_texture(
    ctx: &egui::Context,
    bytes: &[u8],
    name: &str,
    as_white: bool,
) -> Option<egui::TextureHandle> {
    let (w, h, mut rgba) = decode_png_rgba(bytes)?;
    if as_white {
        for px in rgba.chunks_exact_mut(4) {
            px[0] = 255;
            px[1] = 255;
            px[2] = 255;
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

/// Loads the four About link PNG icons from the shared assets folder.
fn load_link_icon_textures(ctx: &egui::Context) -> [Option<egui::TextureHandle>; 4] {
    let load = |file: &str, name: &str, as_white: bool| {
        load_link_icon_texture(ctx, &asset_bytes(file)?, name, as_white)
    };
    [
        load("ui_icons/about_youtube.png", "about-youtube", false),
        load("ui_icons/about_github.png", "about-github", false),
        load("ui_icons/about_bmc.png", "about-bmc", false),
        None,
    ]
}

// ---------------------------------------------------------------------------
// Settings persisted in the Windows Registry (HKCU\Software\DSA Next).
// No JSON / config files: every option is a readable REG_SZ value.
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq)]
struct Persisted {
    glass_level: f32,
    glass_menu: bool,
    still_image: bool,
    live_on: bool,
    /// Backdrop theme label ("Hex", "Sci-Fi", …).
    theme: String,
    /// Selected live wallpaper clip filename (e.g. "lanterns-dusk.mp4").
    live_wallpaper: String,
    intensity: f32,
    speed: f32,
    auto_theme: bool,
    auto_interval: f32,
    auto_boot_animation: bool,
    live_boot_animation: bool,
    /// Timer interval (seconds) for Auto Boot Animation in WSA client.exe.
    auto_boot_interval: f32,
    /// Boot Animation selection read by WSA client.exe; separate from the
    /// `theme` / `live_wallpaper` / `live_on` DSA Next app backdrop keys.
    boot_theme: String,
    boot_wallpaper: String,
    boot_live_on: bool,
    auto_update: bool,
    show_me_update: bool,
    auto_fix: bool,
    auto_fix_interval: f32,
    auto_cleanup: bool,
    auto_cleanup_interval: f32,
    cursor_follow: bool,
    pulse_enabled: bool,
}

impl Default for Persisted {
    fn default() -> Self {
        Self {
            glass_level: 1.0,
            glass_menu: false,
            still_image: true,
            live_on: true,
            theme: AnimStyle::Hex.label().to_string(),
            live_wallpaper: String::new(),
            intensity: 1.0,
            speed: 1.0,
            auto_theme: false,
            auto_interval: 60.0,
            auto_boot_animation: false,
            live_boot_animation: true,
            auto_boot_interval: 60.0,
            boot_theme: AnimStyle::Hex.label().to_string(),
            boot_wallpaper: String::new(),
            boot_live_on: true,
            auto_update: false,
            show_me_update: false,
            auto_fix: false,
            auto_fix_interval: 1.0,
            auto_cleanup: false,
            auto_cleanup_interval: 5.0,
            cursor_follow: true,
            pulse_enabled: true,
        }
    }
}

impl Persisted {
    fn sanitize(&mut self) {
        if !self.glass_level.is_finite() {
            self.glass_level = 1.0;
        }
        self.glass_level = self.glass_level.clamp(0.0, 2.0);
        if !self.intensity.is_finite() {
            self.intensity = 1.0;
        }
        self.intensity = self.intensity.clamp(0.0, 1.50);
        if !self.speed.is_finite() {
            self.speed = 1.0;
        }
        self.speed = self.speed.clamp(0.25, 2.50);
        if !self.auto_interval.is_finite() {
            self.auto_interval = 60.0;
        }
        self.auto_interval = self.auto_interval.clamp(15.0, 600.0);
        if !self.auto_boot_interval.is_finite() {
            self.auto_boot_interval = 60.0;
        }
        self.auto_boot_interval = self.auto_boot_interval.clamp(5.0, 600.0);
        if !self.auto_fix_interval.is_finite() {
            self.auto_fix_interval = 1.0;
        }
        self.auto_fix_interval = self.auto_fix_interval.clamp(0.25, 5.0);
        if !self.auto_cleanup_interval.is_finite() {
            self.auto_cleanup_interval = 5.0;
        }
        self.auto_cleanup_interval =
            CLEANUP_INTERVAL_MINUTES[cleanup_interval_index(self.auto_cleanup_interval)];
        let theme = AnimStyle::from_label(self.theme.trim()).unwrap_or(AnimStyle::Hex);
        self.theme = theme.label().to_string();
        self.live_wallpaper = self.live_wallpaper.trim().to_string();
        let boot_theme =
            AnimStyle::from_label(self.boot_theme.trim()).unwrap_or(AnimStyle::Hex);
        self.boot_theme = boot_theme.label().to_string();
        self.boot_wallpaper = self.boot_wallpaper.trim().to_string();
    }
}

mod persist {
    use super::{dsa_state, Persisted};

    pub fn load() -> Persisted {
        let mut p = Persisted::default();
        let map = dsa_state::all();
        let read_str = |name: &str| map.get(name).cloned();
        let get_bool = |name: &str, d: bool| -> bool {
            match read_str(name) {
                Some(v) => match v.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" | "on" => true,
                    "false" | "0" | "no" | "off" => false,
                    _ => d,
                },
                None => d,
            }
        };
        let get_f32 = |name: &str, d: f32| -> f32 {
            read_str(name)
                .and_then(|v| v.trim().parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(d)
        };
        p.glass_level = get_f32("GlassLevel", p.glass_level);
        p.glass_menu = get_bool("GlassMenu", p.glass_menu);
        p.still_image = get_bool("StillImage", p.still_image);
        p.live_on = get_bool("LiveOn", p.live_on);
        if let Some(v) = read_str("Theme") {
            p.theme = v;
        }
        if let Some(v) = read_str("LiveWallpaper") {
            p.live_wallpaper = v;
        }
        p.intensity = get_f32("Intensity", p.intensity);
        p.speed = get_f32("Speed", p.speed);
        p.auto_theme = get_bool("AutoTheme", p.auto_theme);
        p.auto_interval = get_f32("AutoInterval", p.auto_interval);
        p.auto_boot_interval = get_f32("AutoBootInterval", p.auto_boot_interval);
        p.auto_boot_animation = get_bool("AutoBootAnimation", p.auto_boot_animation);
        p.live_boot_animation = get_bool("LiveBootAnimation", p.live_boot_animation);
        if let Some(v) = read_str("BootTheme") {
            p.boot_theme = v;
        }
        if let Some(v) = read_str("BootWallpaper") {
            p.boot_wallpaper = v;
        }
        p.boot_live_on = get_bool("BootLiveOn", p.boot_live_on);
        p.auto_update = get_bool("AutoUpdate", p.auto_update);
        p.show_me_update = get_bool("ShowMeUpdate", p.show_me_update);
        p.auto_fix = get_bool("AutoFix", p.auto_fix);
        p.auto_fix_interval = get_f32("AutoFixInterval", p.auto_fix_interval);
        p.auto_cleanup = get_bool("AutoCleanup", p.auto_cleanup);
        p.auto_cleanup_interval = get_f32("AutoCleanupInterval", p.auto_cleanup_interval);
        p.cursor_follow = get_bool("CursorFollow", p.cursor_follow);
        p.pulse_enabled = get_bool("PulseEnabled", p.pulse_enabled);
        p.sanitize();
        p
    }

    pub fn save(p: &Persisted) {
        let b = |v: bool| if v { "true" } else { "false" };
        let pairs: [(&str, &str); 24] = [
            ("GlassLevel", &format!("{:.4}", p.glass_level)),
            ("GlassMenu", b(p.glass_menu)),
            ("StillImage", b(p.still_image)),
            ("LiveOn", b(p.live_on)),
            ("Theme", &p.theme),
            ("LiveWallpaper", &p.live_wallpaper),
            ("Intensity", &format!("{:.4}", p.intensity)),
            ("Speed", &format!("{:.4}", p.speed)),
            ("AutoTheme", b(p.auto_theme)),
            ("AutoInterval", &format!("{:.4}", p.auto_interval)),
            ("AutoBootInterval", &format!("{:.4}", p.auto_boot_interval)),
            ("AutoBootAnimation", b(p.auto_boot_animation)),
            ("LiveBootAnimation", b(p.live_boot_animation)),
            ("BootTheme", &p.boot_theme),
            ("BootWallpaper", &p.boot_wallpaper),
            ("BootLiveOn", b(p.boot_live_on)),
            ("AutoUpdate", b(p.auto_update)),
            ("ShowMeUpdate", b(p.show_me_update)),
            ("AutoFix", b(p.auto_fix)),
            ("AutoFixInterval", &format!("{:.4}", p.auto_fix_interval)),
            ("AutoCleanup", b(p.auto_cleanup)),
            ("AutoCleanupInterval", &format!("{:.4}", p.auto_cleanup_interval)),
            ("CursorFollow", b(p.cursor_follow)),
            ("PulseEnabled", b(p.pulse_enabled)),
        ];
        let _ = dsa_state::set_many(&pairs);
    }

}

// ---------------------------------------------------------------------------
// Registry bridge between DSA Next.exe and WSA client.exe (no EXE arguments).
//
// DSA Next publishes detected update availability here; DsaNext polls the
// same key every 3 seconds and writes back the user's chosen action.
//   UpdateAvailable   bool  newer manifest files are available
//   UpdateDowngrade   bool  downgrade manifest files are available
//   UpdateCritical    bool  at least one available update is critical
//   UpdateMessage     str   manifest top-level update_message
//   UpdateDuration    str   snooze duration in seconds from manifest
//                           update_duration (bare = seconds, M = minutes,
//                           H = hours; default 24h)
//   UpdateLaterUntil  str   unix epoch seconds snooze deadline (DsaNext)
//   UpdateNow         bool  apply updates now (DsaNext command)
//   DowngradeNow      bool  apply downgrades now (DsaNext command)
// ---------------------------------------------------------------------------
mod update_bridge {
    use super::dsa_state;
    use std::ffi::c_void;

    // Kept for callers in the background service: with the JSON store in the
    // single DSA Next install directory, no per-user hive switching is needed.
    #[allow(dead_code)]
    pub fn user_root() -> *mut c_void {
        std::ptr::null_mut()
    }

    pub fn set_user_root(_root: *mut c_void) {}

    pub fn clear_user_root() {}

    fn read_str(name: &str) -> Option<String> {
        dsa_state::get(name)
    }

    pub fn read_bool(name: &str) -> bool {
        match read_str(name) {
            Some(v) => matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "true" | "1" | "yes" | "on"
            ),
            None => false,
        }
    }

    pub fn write_str(name: &str, value: &str) -> bool {
        dsa_state::set(name, value)
    }

    fn delete_value(name: &str) {
        dsa_state::remove(name);
    }

    pub fn unix_now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    pub fn read_snooze_until() -> u64 {
        read_str("UpdateLaterUntil")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(0)
    }

    pub fn read_update_now() -> bool {
        read_bool("UpdateNow")
    }

    pub fn read_downgrade_now() -> bool {
        read_bool("DowngradeNow")
    }

    pub fn write_notice(
        update_available: bool,
        downgrade_available: bool,
        critical: bool,
        message: &str,
        duration_secs: u64,
    ) {
        let b = |v: bool| if v { "true" } else { "false" };
        write_str("UpdateAvailable", b(update_available));
        write_str("UpdateDowngrade", b(downgrade_available));
        write_str("UpdateCritical", b(critical));
        write_str("UpdateMessage", message);
        write_str("UpdateDuration", &duration_secs.to_string());
    }

    pub fn clear_notice() {
        delete_value("UpdateAvailable");
        delete_value("UpdateDowngrade");
        delete_value("UpdateCritical");
        delete_value("UpdateMessage");
        delete_value("UpdateDuration");
    }

    pub fn clear_commands() {
        delete_value("UpdateNow");
        delete_value("DowngradeNow");
    }

    pub fn clear_snooze() {
        delete_value("UpdateLaterUntil");
    }
}

// ---------------------------------------------------------------------------
// Taskbar icon — winit's ViewportBuilder::with_icon only sends WM_SETICON with
// ICON_SMALL on Windows, which leaves the taskbar button / Alt-Tab entry using
// no large icon. Load a proper multi-size ICO and set ICON_BIG + ICON_SMALL on
// the real HWND (and the window class) once the window exists.
// ---------------------------------------------------------------------------
mod win_icon {
    use std::ffi::c_void;
    use std::path::PathBuf;

    const IMAGE_ICON: u32 = 1;
    const LR_LOADFROMFILE: u32 = 0x0000_0010;
    const LR_DEFAULTSIZE: u32 = 0x0000_0040;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const GCLP_HICON: i32 = -14;
    const GCLP_HICONSM: i32 = -34;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;

    #[cfg(target_os = "windows")]
#[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn LoadImageW(
            hinst: *mut c_void,
            name: *const u16,
            typ: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> *mut c_void;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn SetClassLongPtrW(hwnd: *mut c_void, index: i32, value: isize) -> isize;
        fn GetSystemMetrics(index: i32) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn load_icon(hinst: *mut c_void, cx: i32, cy: i32, flags: u32) -> *mut c_void {
        // Group icon resource ID 1 is what scripts\patch_exe.py writes.
        let res_id = 1usize as *const u16;
        let h = unsafe { LoadImageW(hinst, res_id, IMAGE_ICON, cx, cy, flags) };
        if !h.is_null() {
            return h;
        }
        // Fallback: assets\icon.ico beside the EXE or in the working dir.
        let mut roots: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                roots.push(dir.join("assets").join("icon.ico"));
                roots.push(dir.join("icon.ico"));
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            roots.push(cwd.join("assets").join("icon.ico"));
        }
        for p in roots {
            if !p.is_file() {
                continue;
            }
            let path = wide(&p.to_string_lossy());
            let h = unsafe {
                LoadImageW(
                    std::ptr::null_mut(),
                    path.as_ptr(),
                    IMAGE_ICON,
                    cx,
                    cy,
                    LR_LOADFROMFILE | flags,
                )
            };
            if !h.is_null() {
                return h;
            }
        }
        std::ptr::null_mut()
    }

    /// Attach the large + small icons to the app window. Returns false only
    /// while the window cannot be found yet (retried next frame).
    pub fn apply() -> bool {
        let title = wide(crate::APP_NAME);
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if hwnd.is_null() {
            return false;
        }
        let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
        let big = load_icon(hinst, 0, 0, LR_DEFAULTSIZE);
        let sx = unsafe { GetSystemMetrics(SM_CXSMICON) };
        let sy = unsafe { GetSystemMetrics(SM_CYSMICON) };
        let small = load_icon(hinst, sx, sy, 0);
        unsafe {
            if !big.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG, big as isize);
                SetClassLongPtrW(hwnd, GCLP_HICON, big as isize);
            }
            if !small.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small as isize);
                SetClassLongPtrW(hwnd, GCLP_HICONSM, small as isize);
            }
        }
        true
    }

    /// Window handle for the main DSA Next settings window, once created.
    pub fn hwnd() -> Option<isize> {
        let title = wide(crate::APP_NAME);
        let h = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if h.is_null() {
            None
        } else {
            Some(h as isize)
        }
    }
}

// ---------------------------------------------------------------------------
// Shadow-area click-through support for the frameless settings window.
// ---------------------------------------------------------------------------
mod win_mouse {
    use std::ffi::c_void;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[cfg(target_os = "windows")]
#[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn ScreenToClient(hwnd: *mut c_void, point: *mut Point) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    /// Global cursor position converted to this window's client pixels.
    pub fn cursor_client_pos(hwnd: isize) -> Option<(i32, i32)> {
        let mut pt = Point { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } == 0 {
            return None;
        }
        if unsafe { ScreenToClient(hwnd as *mut c_void, &mut pt) } == 0 {
            return None;
        }
        Some((pt.x, pt.y))
    }
}

// ---------------------------------------------------------------------------
// WSA installation check — runs before the window is created. Installed means
// the normal "DSA Next" tab with an empty placeholder; not installed means
// the first tab becomes "DSA Next Installer" and shows the intro flow.
// ---------------------------------------------------------------------------
/// WSA Virtualization Bypass for the installer's "Checking System" step.
/// Mirrors app.py's virtualization_bypass_for_wsa checks and fixes.
mod syscheck {
    use std::io::Read;
    #[cfg(target_os = "windows")]
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// Row labels mirror app.py's check_sub_status inside
    /// virtualization_bypass_for_wsa.
    pub const ROWS: [&str; 6] = [
        "Checking Hyper-V features",
        "Checking for problematic Windows Updates",
        "Checking WSL feature",
        "Adding Defender exclusion",
        "Applying registry fix (VBS)",
        "Applying registry fix (FsDepends)",
    ];

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum RowPhase {
        Pending,
        Checking,
        Done,
    }

    #[derive(Clone, Copy)]
    pub struct RowState {
        pub phase: RowPhase,
        pub detail: &'static str,
    }

    impl RowState {
        const fn pending() -> Self {
            Self {
                phase: RowPhase::Pending,
                detail: "",
            }
        }
    }

    /// Live snapshot sent after every sequential bypass step so the UI shows
    /// exactly one row as Checking while later rows stay Pending.
    #[derive(Clone, Copy)]
    pub struct CheckProgress {
        pub rows: [RowState; 6],
        pub restart_needed: bool,
    }

    impl CheckProgress {
        pub fn initial() -> Self {
            Self {
                rows: [RowState::pending(); 6],
                restart_needed: false,
            }
        }
    }

    /// Messages sent from the background bypass thread.
    pub enum CheckEvent {
        Progress(CheckProgress),
        Done(CheckResult),
    }

    pub struct CheckResult {
        pub rows: [RowState; 6],
        pub restart_needed: bool,
    }

    // --- System Check (step 1) -------------------------------------------
    pub const SCAN_ROWS: [&str; 7] = [
        "Windows Version",
        "Hardware Virtualization",
        "Hyper-V",
        "Virtual Machine Platform",
        "Windows Hypervisor Platform",
        "Windows Subsystem for Linux",
        "DSA Next Installed",
    ];

    const FEATURES: [(&str, &str); 4] = [
        ("Microsoft-Hyper-V", "Hyper-V"),
        ("VirtualMachinePlatform", "Virtual Machine Platform"),
        ("HypervisorPlatform", "Windows Hypervisor Platform"),
        ("Microsoft-Windows-Subsystem-Linux", "Windows Subsystem for Linux"),
    ];

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum ScanStatus {
        Pending,
        Checking,
        Ready,
        PendingRestart,
        Disabled,
        Warning,
        Failed,
    }

    #[derive(Clone, Copy)]
    pub struct ScanRow {
        pub status: ScanStatus,
        pub detail: &'static str,
    }

    impl ScanRow {
        const fn pending() -> Self {
            Self {
                status: ScanStatus::Pending,
                detail: "",
            }
        }
    }

    #[derive(Clone, Copy)]
    pub struct ScanProgress {
        pub rows: [ScanRow; 7],
        pub missing_features: bool,
        pub bios_disabled: bool,
        pub restart_needed: bool,
    }

    impl ScanProgress {
        pub fn initial() -> Self {
            Self {
                rows: [ScanRow::pending(); 7],
                missing_features: false,
                bios_disabled: false,
                restart_needed: false,
            }
        }
    }

    #[derive(Clone, Copy)]
    pub struct ScanResult {
        pub rows: [ScanRow; 7],
        pub missing_features: bool,
        pub bios_disabled: bool,
        pub restart_needed: bool,
        pub missing: [bool; 4],
    }

    pub enum ScanEvent {
        Progress(ScanProgress),
        Done(ScanResult),
    }

    pub fn failed_scan_result() -> ScanResult {
        ScanProgress {
            rows: [ScanRow {
                status: ScanStatus::Warning,
                detail: "Unknown",
            }; 7],
            missing_features: false,
            bios_disabled: false,
            restart_needed: false,
        }
        .into_result([false; 4])
    }

    impl ScanProgress {
        fn into_result(self, missing: [bool; 4]) -> ScanResult {
            ScanResult {
                rows: self.rows,
                missing_features: self.missing_features,
                bios_disabled: self.bios_disabled,
                restart_needed: self.restart_needed,
                missing,
            }
        }
    }

    fn run_code(program: &str, args: &[String], timeout: Duration) -> Option<i32> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .ok()?;
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return status.code(),
                Ok(None) => {
                    if started.elapsed() >= timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    }

    fn run_capture(program: &str, args: &[String], timeout: Duration) -> Option<String> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .ok()?;
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => {
                    let mut buf = Vec::new();
                    if let Some(mut stdout) = child.stdout.take() {
                        let _ = stdout.read_to_end(&mut buf);
                    }
                    return Some(String::from_utf8_lossy(&buf).to_string());
                }
                Ok(None) => {
                    if started.elapsed() >= timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    }

    fn ps_args(script: &str) -> Vec<String> {
        vec![
            "-NoProfile".to_string(),
            "-Command".to_string(),
            script.to_string(),
        ]
    }

    fn ps_code(script: &str, timeout_secs: u64) -> Option<i32> {
        run_code(
            "powershell.exe",
            &ps_args(script),
            Duration::from_secs(timeout_secs),
        )
    }

    fn ps_capture(script: &str, timeout_secs: u64) -> Option<String> {
        run_capture(
            "powershell.exe",
            &ps_args(script),
            Duration::from_secs(timeout_secs),
        )
    }

    fn cancelled(cancel: &AtomicBool) -> bool {
        cancel.load(Ordering::Relaxed)
    }

    /// app.py `_feature_pending_restart`.
    fn feature_pending_restart(feature: &str) -> bool {
        let script = format!(
            "(Get-WindowsOptionalFeature -Online -FeatureName '{}').State",
            feature
        );
        match ps_capture(&script, 30) {
            Some(out) => {
                let state = out.trim().to_ascii_lowercase();
                state.contains("pendingrestart") || state.contains("pending")
            }
            None => false,
        }
    }

    /// app.py `_ensure_hyper_v`.
    fn ensure_hyper_v(cancel: &AtomicBool) -> bool {
        if cancelled(cancel) {
            return false;
        }
        let mut restart_needed = false;
        for feat in [
            "Microsoft-Hyper-V",
            "VirtualMachinePlatform",
            "HypervisorPlatform",
        ] {
            let script = format!(
                "Enable-WindowsOptionalFeature -Online -FeatureName {} -All -NoRestart -ErrorAction SilentlyContinue",
                feat
            );
            if ps_code(&script, 60) == Some(0) && feature_pending_restart(feat) {
                restart_needed = true;
            }
        }
        restart_needed
    }

    /// app.py `_uninstall_problematic_kbs`.
    fn uninstall_problematic_kbs(cancel: &AtomicBool) {
        if cancelled(cancel) {
            return;
        }
        for kb in ["KB5062553", "KB5064081", "KB5072033", "KB5094126"] {
            if cancelled(cancel) {
                return;
            }
            let check = format!("Get-HotFix -Id {} -ErrorAction SilentlyContinue", kb);
            if let Some(out) = ps_capture(&check, 30) {
                if out.contains(kb) {
                    let uninstall = format!(
                        "wusa.exe /uninstall /kb:{} /quiet /norestart",
                        kb
                    );
                    let _ = ps_code(&uninstall, 120);
                }
            }
        }
    }

    /// app.py `_ensure_wsl`.
    fn ensure_wsl(cancel: &AtomicBool) -> bool {
        if cancelled(cancel) {
            return false;
        }
        let feat = "Microsoft-Windows-Subsystem-Linux";
        let script = format!(
            "Enable-WindowsOptionalFeature -Online -FeatureName {} -All -NoRestart -ErrorAction SilentlyContinue",
            feat
        );
        ps_code(&script, 60) == Some(0) && feature_pending_restart(feat)
    }

    /// Defender exclusion folder; DSA Next's own install folder is the
    /// equivalent of app.py's WSA_DEST_DIR.
    fn wsa_dest_dir() -> String {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.to_string_lossy().to_string();
            }
        }
        let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
        format!("{}\\DSA Next", pf)
    }

    /// app.py `_add_defender_exclusion`.
    fn add_defender_exclusion(cancel: &AtomicBool) {
        if cancelled(cancel) {
            return;
        }
        let path = wsa_dest_dir();
        let script = format!("Add-MpPreference -ExclusionPath '{}' -ErrorAction Stop", path);
        let _ = ps_code(&script, 30);
    }

    /// app.py `_apply_registry_vbs_fix`.
    fn apply_registry_vbs_fix(cancel: &AtomicBool) {
        if cancelled(cancel) {
            return;
        }
        let args: Vec<String> = [
            "add",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
            "/v",
            "EnableVirtualizationBasedSecurity",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let _ = run_code("reg", &args, Duration::from_secs(15));
    }

    /// app.py `_apply_registry_fsdepends_fix`.
    fn apply_registry_fsdepends_fix(cancel: &AtomicBool) {
        if cancelled(cancel) {
            return;
        }
        let args: Vec<String> = [
            "add",
            r"HKLM\SYSTEM\CurrentControlSet\Services\FsDepends",
            "/v",
            "Start",
            "/t",
            "REG_DWORD",
            "/d",
            "0",
            "/f",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let _ = run_code("reg", &args, Duration::from_secs(15));
    }

    /// Run app.py's virtualization_bypass_for_wsa strictly one step at a time,
    /// reporting a fresh snapshot after every step.
    pub fn run<F: FnMut(CheckProgress)>(
        cancel: Arc<AtomicBool>,
        mut on_progress: F,
    ) -> CheckResult {
        let mut p = CheckProgress::initial();
        on_progress(p);

        for i in 0..ROWS.len() {
            if cancelled(&cancel) {
                break;
            }
            p.rows[i].phase = RowPhase::Checking;
            on_progress(p);
            match i {
                0 => {
                    if ensure_hyper_v(&cancel) {
                        p.restart_needed = true;
                    }
                    p.rows[i].detail = "All enabled";
                }
                1 => {
                    uninstall_problematic_kbs(&cancel);
                    p.rows[i].detail = "OK";
                }
                2 => {
                    if ensure_wsl(&cancel) {
                        p.restart_needed = true;
                    }
                    p.rows[i].detail = "OK";
                }
                3 => {
                    add_defender_exclusion(&cancel);
                    p.rows[i].detail = "Excluded";
                }
                4 => {
                    apply_registry_vbs_fix(&cancel);
                    p.rows[i].detail = "Applied";
                }
                5 => {
                    apply_registry_fsdepends_fix(&cancel);
                    p.rows[i].detail = "Applied";
                }
                _ => {}
            }
            if cancelled(&cancel) {
                break;
            }
            p.rows[i].phase = RowPhase::Done;
            on_progress(p);
        }

        CheckResult {
            rows: p.rows,
            restart_needed: p.restart_needed,
        }
    }

    // --- System Check scanner (step 1) -----------------------------------

    fn windows_version_row() -> ScanRow {
        if let Some(out) = ps_capture("[System.Environment]::OSVersion.Version.Build", 15) {
            if let Ok(build) = out.trim().parse::<u32>() {
                if build >= 22000 {
                    return ScanRow {
                        status: ScanStatus::Ready,
                        detail: "Windows 11",
                    };
                }
                return ScanRow {
                    status: ScanStatus::Ready,
                    detail: "Windows 10",
                };
            }
        }
        ScanRow {
            status: ScanStatus::Warning,
            detail: "Unknown",
        }
    }

    /// app.py `_check_bios_virtualization` (all five fallbacks).
    fn bios_virtualization_enabled() -> bool {
        if let Some(out) = ps_capture(
            "Get-CimInstance -ClassName Win32_Processor | Select-Object -First 1 -ExpandProperty VirtualizationFirmwareEnabled",
            15,
        ) {
            if out.trim().eq_ignore_ascii_case("true") {
                return true;
            }
        }
        if let Some(out) = run_capture("systeminfo", &[], Duration::from_secs(30)) {
            let lower = out.to_ascii_lowercase();
            if lower.contains("a hypervisor has been detected") {
                return true;
            }
            if let Some(pos) = lower.find("hyper-v requirements") {
                let tail = &lower[pos..];
                let seg: String = tail.chars().take(240).collect();
                if seg.contains("yes") {
                    return true;
                }
            }
        }
        if let Some(out) = ps_capture(
            "(Get-ComputerInfo -Property HyperVRequirementVirtualizationFirmwareEnabled -ErrorAction SilentlyContinue).HyperVRequirementVirtualizationFirmwareEnabled",
            15,
        ) {
            if out.trim().eq_ignore_ascii_case("true") {
                return true;
            }
        }
        if let Some(out) = ps_capture(
            "(Get-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All -ErrorAction SilentlyContinue).State",
            15,
        ) {
            if out.trim().eq_ignore_ascii_case("enabled") {
                return true;
            }
        }
        if let Some(out) = ps_capture(
            "(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Configuration Manager' -ErrorAction SilentlyContinue).VmMonitorModeExtensions",
            10,
        ) {
            let t = out.trim().to_ascii_lowercase();
            if !t.is_empty() && t != "false" && t != "0" {
                return true;
            }
        }
        false
    }

    fn feature_state(feature: &str) -> Option<String> {
        let script = format!(
            "(Get-WindowsOptionalFeature -Online -FeatureName '{}').State",
            feature
        );
        ps_capture(&script, 30).map(|s| s.trim().to_ascii_lowercase())
    }

    fn evaluate_feature(feature: &str) -> (ScanRow, bool, bool) {
        match feature_state(feature) {
            Some(s) if s == "enabled" => (
                ScanRow {
                    status: ScanStatus::Ready,
                    detail: "Ready",
                },
                false,
                false,
            ),
            Some(s) if s.contains("pending") => (
                ScanRow {
                    status: ScanStatus::PendingRestart,
                    detail: "Restart pending",
                },
                false,
                true,
            ),
            _ => (
                ScanRow {
                    status: ScanStatus::Disabled,
                    detail: "Disabled",
                },
                true,
                false,
            ),
        }
    }

    fn wsa_installed_now() -> bool {
        super::wsa_check::is_installed()
    }

    fn run_scan_impl<F: FnMut(ScanProgress)>(
        cancel: &AtomicBool,
        mut on_progress: F,
        force_restart: bool,
    ) -> ScanResult {
        let mut p = ScanProgress::initial();
        on_progress(p);
        let mut missing = [false; 4];
        for i in 0..SCAN_ROWS.len() {
            if cancelled(cancel) {
                break;
            }
            p.rows[i].status = ScanStatus::Checking;
            p.rows[i].detail = "Checking...";
            on_progress(p);
            match i {
                0 => p.rows[0] = windows_version_row(),
                1 => {
                    let enabled = bios_virtualization_enabled();
                    p.bios_disabled = !enabled;
                    p.rows[1] = if enabled {
                        ScanRow {
                            status: ScanStatus::Ready,
                            detail: "Ready",
                        }
                    } else {
                        ScanRow {
                            status: ScanStatus::Disabled,
                            detail: "Disabled",
                        }
                    };
                }
                2..=5 => {
                    let fi = i - 2;
                    let (row, miss, pending) = evaluate_feature(FEATURES[fi].0);
                    p.rows[i] = row;
                    if miss {
                        missing[fi] = true;
                        p.missing_features = true;
                    }
                    if pending {
                        p.restart_needed = true;
                    }
                }
                _ => {
                    if wsa_installed_now() {
                        p.rows[6] = ScanRow {
                            status: ScanStatus::Ready,
                            detail: "Found",
                        };
                    } else {
                        p.rows[6] = ScanRow {
                            status: ScanStatus::Warning,
                            detail: "Not Installed",
                        };
                    }
                }
            }
            if cancelled(cancel) {
                break;
            }
            on_progress(p);
        }
        if force_restart {
            p.restart_needed = true;
        }
        p.into_result(missing)
    }

    /// Scan Windows version, BIOS virtualization, required features and WSA.
    pub fn run_scan<F: FnMut(ScanProgress)>(
        cancel: Arc<AtomicBool>,
        on_progress: F,
    ) -> ScanResult {
        run_scan_impl(&cancel, on_progress, false)
    }

    fn enable_feature(name: &str, cancel: &AtomicBool) -> bool {
        if cancelled(cancel) {
            return false;
        }
        let script = format!(
            "Enable-WindowsOptionalFeature -Online -FeatureName '{}' -All -NoRestart -ErrorAction Stop",
            name
        );
        if ps_code(&script, 120) == Some(0) {
            return true;
        }
        if cancelled(cancel) {
            return false;
        }
        let fname = format!("/FeatureName:{}", name);
        let args: Vec<String> = [
            "/online",
            "/Enable-Feature",
            fname.as_str(),
            "/All",
            "/NoRestart",
            "/Quiet",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        matches!(
            run_code("dism", &args, Duration::from_secs(120)),
            Some(0) | Some(3010)
        )
    }

    /// Enable every feature the System Check flagged as disabled, then rescan.
    pub fn enable_features_and_scan<F: FnMut(ScanProgress)>(
        cancel: Arc<AtomicBool>,
        missing: [bool; 4],
        mut on_progress: F,
    ) -> ScanResult {
        let mut p = ScanProgress::initial();
        on_progress(p);
        let mut any_enabled = false;
        for fi in 0..4 {
            if !missing[fi] {
                continue;
            }
            if cancelled(&cancel) {
                break;
            }
            let row_idx = fi + 2;
            p.rows[row_idx].status = ScanStatus::Checking;
            p.rows[row_idx].detail = "Enabling...";
            on_progress(p);
            if enable_feature(FEATURES[fi].0, &cancel) {
                any_enabled = true;
                p.rows[row_idx].status = ScanStatus::PendingRestart;
                p.rows[row_idx].detail = "Enabled (restart pending)";
            } else {
                p.rows[row_idx].status = ScanStatus::Failed;
                p.rows[row_idx].detail = "Failed";
            }
            on_progress(p);
        }
        if cancelled(&cancel) {
            return p.into_result(missing);
        }
        run_scan_impl(&cancel, on_progress, any_enabled)
    }

    /// Execute the Windows shutdown/restart command used by Restart Now.
    pub fn restart_pc() {
        let args: Vec<String> = ["/r", "/t", "1"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let _ = run_code("shutdown", &args, Duration::from_secs(10));
    }
}

// ---------------------------------------------------------------------------
// One-time reopen after restart: HKCU RunOnce value pointing at this exe.
// Shared by the Restart Required dialog and the BIOS virtualization Close.
// ---------------------------------------------------------------------------
mod runonce {
    use std::ffi::c_void;

    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;
    const VALUE_NAME: &str = "DSANextResume";

    #[cfg(target_os = "windows")]
#[link(name = "advapi32")]
    extern "system" {
        fn RegCreateKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            reserved: u32,
            class: *mut u16,
            options: u32,
            sam: u32,
            security: *const c_void,
            result: *mut *mut c_void,
            disposition: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hkey: *mut c_void,
            value: *const u16,
            reserved: u32,
            vtype: u32,
            data: *const u8,
            data_size: u32,
        ) -> i32;
        fn RegDeleteValueW(hkey: *mut c_void, value: *const u16) -> i32;
        fn RegCloseKey(hkey: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn hkcu() -> *mut c_void {
        (0x80000001u32 as i32) as isize as *mut c_void
    }

    fn open_runonce() -> Option<*mut c_void> {
        let sub = wide(r"Software\Microsoft\Windows\CurrentVersion\RunOnce");
        unsafe {
            let mut key: *mut c_void = std::ptr::null_mut();
            let mut disp = 0u32;
            if RegCreateKeyExW(
                hkcu(),
                sub.as_ptr(),
                0,
                std::ptr::null_mut(),
                0,
                KEY_SET_VALUE,
                std::ptr::null(),
                &mut key,
                &mut disp,
            ) != 0
            {
                return None;
            }
            Some(key)
        }
    }

    /// Write the quoted current executable path to HKCU RunOnce.
    pub fn register() -> bool {
        let Some(exe) = std::env::current_exe().ok() else {
            return false;
        };
        let val = format!("\"{}\"", exe.to_string_lossy());
        let data: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
        let name = wide(VALUE_NAME);
        let Some(key) = open_runonce() else {
            return false;
        };
        let r = unsafe {
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * std::mem::size_of::<u16>()) as u32,
            )
        };
        unsafe {
            RegCloseKey(key);
        }
        r == 0
    }

    /// Clear the RunOnce value after the app resumes / at startup.
    pub fn remove() {
        let name = wide(VALUE_NAME);
        let Some(key) = open_runonce() else {
            return;
        };
        unsafe {
            RegDeleteValueW(key, name.as_ptr());
            RegCloseKey(key);
        }
    }
}

mod wsa_check {
    /// WSA is installed when `(Get-AppxPackage -AllUsers -Name
    /// MicrosoftCorporationII.WindowsSubsystemForAndroid).InstallLocation`
    /// resolves to an existing package directory.
    pub fn is_installed() -> bool {
        super::wsa_settings::wsa_install_root().is_some()
    }
}

// ---------------------------------------------------------------------------
// Background update service ("WSN Extra background service").
//
// The same DSA Next.exe binary acts as the SCM service when Windows starts
// it through the service control dispatcher (no CLI arguments are used).
// Every GUI launch registers / updates the service ImagePath to the exe it
// is currently running from, so moving the exe (Testing -> Product) moves
// the background service with it. When the GUI is not running, the service
// drives the same filesync update engine against the logged-in user's
// HKCU\Software\DSA Next (mapped through HKEY_USERS\<SID>):
//   * AutoUpdate=true  -> periodic check + automatic update apply
//   * ShowMeUpdate=true -> periodic check + notice publication only
//   * UpdateNow / DowngradeNow commands -> verified apply, cleanup
// The GUI keeps the Global\DSA-Next-GUI-Active mutex while open, so the
// service idles while DSA Next.exe is handling the flow itself.
// ---------------------------------------------------------------------------
mod service {
    use eframe::egui;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    pub const SERVICE_NAME: &str = "WSN Extra background service";
    const GUI_MUTEX_NAME: &str = "Global\\DSA-Next-GUI-Active";

    const HKEY_USERS: isize = 0x80000003u32 as i32 as isize;
    const KEY_READ: u32 = 0x20019;
    const KEY_ALL_ACCESS: u32 = 0xF003F;
    const KEY_USER_RW: u32 = 0x2001F;

    const SC_MANAGER_CONNECT: u32 = 0x0001;
    const SC_MANAGER_CREATE_SERVICE: u32 = 0x0002;
    const SERVICE_QUERY_CONFIG: u32 = 0x0001;
    const SERVICE_CHANGE_CONFIG: u32 = 0x0002;
    const SERVICE_QUERY_STATUS: u32 = 0x0004;
    const SERVICE_START: u32 = 0x0010;
    const SERVICE_STOP: u32 = 0x0020;
    const SERVICE_WIN32_OWN_PROCESS: u32 = 0x00000010;
    const SERVICE_AUTO_START: u32 = 0x00000002;
    const SERVICE_ERROR_NORMAL: u32 = 0x00000001;
    const SERVICE_NO_CHANGE: u32 = 0xFFFF_FFFF;

    const SERVICE_CONTROL_STOP: u32 = 1;
    const SERVICE_CONTROL_INTERROGATE: u32 = 4;
    const SERVICE_CONTROL_SHUTDOWN: u32 = 5;
    const SERVICE_ACCEPT_STOP: u32 = 0x00000001;
    const SERVICE_ACCEPT_SHUTDOWN: u32 = 0x00000004;
    const SERVICE_STOPPED: u32 = 1;
    const SERVICE_START_PENDING: u32 = 2;
    const SERVICE_STOP_PENDING: u32 = 3;
    const SERVICE_RUNNING: u32 = 4;

    const SYNCHRONIZE: u32 = 0x0010_0000;
    const ERROR_FAILED_SERVICE_CONTROLLER_CONNECT: u32 = 1063;
    const DACL_SECURITY_INFORMATION: u32 = 0x0000_0004;
    const SDDL_REVISION_1: u32 = 1;

    static STOP: AtomicBool = AtomicBool::new(false);

    #[repr(C)]
    #[allow(non_snake_case)]
    struct ServiceStatus {
        dwServiceType: u32,
        dwCurrentState: u32,
        dwControlsAccepted: u32,
        dwWin32ExitCode: u32,
        dwServiceSpecificExitCode: u32,
        dwCheckPoint: u32,
        dwWaitHint: u32,
    }

    impl Default for ServiceStatus {
        fn default() -> Self {
            Self {
                dwServiceType: SERVICE_WIN32_OWN_PROCESS,
                dwCurrentState: SERVICE_STOPPED,
                dwControlsAccepted: 0,
                dwWin32ExitCode: 0,
                dwServiceSpecificExitCode: 0,
                dwCheckPoint: 0,
                dwWaitHint: 0,
            }
        }
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct QueryServiceConfigData {
        dwServiceType: u32,
        dwStartType: u32,
        dwErrorControl: u32,
        lpBinaryPathName: *mut u16,
        lpLoadOrderGroup: *mut u16,
        dwTagId: u32,
        lpDependencies: *mut u16,
        lpServiceStartName: *mut u16,
        lpDisplayName: *mut u16,
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct ServiceTableEntryW {
        lpServiceName: *mut u16,
        lpServiceProc: Option<extern "system" fn(u32, *mut *mut u16)>,
    }

    #[cfg(target_os = "windows")]
#[link(name = "advapi32")]
    extern "system" {
        fn OpenSCManagerW(
            lpMachineName: *const u16,
            lpDatabaseName: *const u16,
            dwDesiredAccess: u32,
        ) -> *mut c_void;
        fn CreateServiceW(
            hSCManager: *mut c_void,
            lpServiceName: *const u16,
            lpDisplayName: *const u16,
            dwDesiredAccess: u32,
            dwServiceType: u32,
            dwStartType: u32,
            dwErrorControl: u32,
            lpBinaryPathName: *const u16,
            lpLoadOrderGroup: *const u16,
            lpdwTagId: *mut u32,
            lpDependencies: *const u16,
            lpServiceStartName: *const u16,
            lpPassword: *const u16,
        ) -> *mut c_void;
        fn OpenServiceW(
            hSCManager: *mut c_void,
            lpServiceName: *const u16,
            dwDesiredAccess: u32,
        ) -> *mut c_void;
        fn ChangeServiceConfigW(
            hService: *mut c_void,
            dwServiceType: u32,
            dwStartType: u32,
            dwErrorControl: u32,
            lpBinaryPathName: *const u16,
            lpLoadOrderGroup: *const u16,
            lpdwTagId: *mut u32,
            lpDependencies: *const u16,
            lpServiceStartName: *const u16,
            lpPassword: *const u16,
            lpDisplayName: *const u16,
        ) -> i32;
        fn QueryServiceConfigW(
            hService: *mut c_void,
            lpServiceConfig: *mut c_void,
            cbBufSize: u32,
            pcbBytesNeeded: *mut u32,
        ) -> i32;
        fn QueryServiceStatus(
            hService: *mut c_void,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32;
        fn StartServiceW(
            hService: *mut c_void,
            dwNumServiceArgs: u32,
            lpServiceArgVectors: *const *const u16,
        ) -> i32;
        fn ControlService(
            hService: *mut c_void,
            dwControl: u32,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32;
        fn CloseServiceHandle(hSCObject: *mut c_void) -> i32;
        fn StartServiceCtrlDispatcherW(
            lpServiceStartTable: *const ServiceTableEntryW,
        ) -> i32;
        fn RegisterServiceCtrlHandlerExW(
            lpServiceName: *const u16,
            lpHandlerProc: Option<
                extern "system" fn(u32, u32, *mut c_void, *mut c_void) -> u32,
            >,
            lpContext: *mut c_void,
        ) -> *mut c_void;
        fn SetServiceStatus(
            hServiceStatus: *mut c_void,
            lpServiceStatus: *mut ServiceStatus,
        ) -> i32;
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            StringSecurityDescriptor: *const u16,
            StringSDRevision: u32,
            SecurityDescriptor: *mut *mut c_void,
            SecurityDescriptorSize: *mut u32,
        ) -> i32;
        fn SetServiceObjectSecurity(
            hService: *mut c_void,
            dwSecurityInformation: u32,
            lpSecurityDescriptor: *mut c_void,
        ) -> i32;
        fn RegOpenKeyExW(
            hkey: *mut c_void,
            subkey: *const u16,
            options: u32,
            sam: u32,
            result: *mut *mut c_void,
        ) -> i32;
        fn RegEnumKeyExW(
            hkey: *mut c_void,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_len: *mut u32,
            last_write: *mut c_void,
        ) -> i32;
        fn RegCloseKey(hkey: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const c_void, owner: i32, name: *const u16) -> *mut c_void;
        fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn CloseHandle(h: *mut c_void) -> i32;
        fn GetLastError() -> u32;
        fn LocalFree(h: *mut c_void) -> *mut c_void;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn normalize_bin_path(path: &str) -> String {
        let mut s = path.trim().to_string();
        if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
            s = s[1..s.len() - 1].to_string();
        }
        s.replace('/', "\\").to_ascii_lowercase()
    }

    unsafe fn wide_ptr_to_string(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while len < 32768 && *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }

    /// True when this process was launched by the service control manager.
    /// For a normal GUI launch the dispatcher fails with error 1063 and the
    /// app continues its regular startup path.
    pub fn run_if_service() -> bool {
        let mut name = wide(SERVICE_NAME);
        let table = [
            ServiceTableEntryW {
                lpServiceName: name.as_mut_ptr(),
                lpServiceProc: Some(service_main),
            },
            ServiceTableEntryW {
                lpServiceName: std::ptr::null_mut(),
                lpServiceProc: None,
            },
        ];
        let ok = unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) };
        if ok != 0 {
            return true;
        }
        let err = unsafe { GetLastError() };
        if err == ERROR_FAILED_SERVICE_CONTROLLER_CONNECT {
            return false;
        }
        // Started by SCM but the dispatcher could not connect: do not try to
        // open a GUI in session 0.
        true
    }

    /// Create / update the service registration so ImagePath always points to
    /// the executable that is currently running. If the path changed while
    /// the service was running, restart it from the new location.
    pub fn ensure_registered() {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let exe_str = exe.to_string_lossy().into_owned();
        let bin_path = format!("\"{}\"", exe_str);
        let access = SERVICE_QUERY_CONFIG
            | SERVICE_CHANGE_CONFIG
            | SERVICE_QUERY_STATUS
            | SERVICE_START
            | SERVICE_STOP;
        unsafe {
            let scm = OpenSCManagerW(
                std::ptr::null(),
                std::ptr::null(),
                SC_MANAGER_CONNECT | SC_MANAGER_CREATE_SERVICE,
            );
            if scm.is_null() {
                return;
            }
            let name = wide(SERVICE_NAME);
            let mut svc = OpenServiceW(scm, name.as_ptr(), access);
            if svc.is_null() {
                let display = wide(SERVICE_NAME);
                let bin = wide(&bin_path);
                svc = CreateServiceW(
                    scm,
                    name.as_ptr(),
                    display.as_ptr(),
                    access,
                    SERVICE_WIN32_OWN_PROCESS,
                    SERVICE_AUTO_START,
                    SERVICE_ERROR_NORMAL,
                    bin.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                );
            }
            if svc.is_null() {
                CloseServiceHandle(scm);
                return;
            }
            // Let the interactive user stop/query/start the service without
            // elevation so dev builds can release the running exe lock before
            // rebuilding. CHANGE_CONFIG / WRITE_DAC stay admin-only so nobody
            // can redirect the LocalSystem ImagePath.
            let sddl = wide(
                "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWRPWPLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)",
            );
            let mut sd: *mut c_void = std::ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut sd,
                std::ptr::null_mut(),
            ) != 0
                && !sd.is_null()
            {
                let _ = SetServiceObjectSecurity(svc, DACL_SECURITY_INFORMATION, sd);
                LocalFree(sd);
            }
            let mut path_same = false;
            let mut need_config = true;
            let mut needed = 0u32;
            let mut buf = vec![0u64; 512];
            let mut ok = QueryServiceConfigW(
                svc,
                buf.as_mut_ptr() as *mut c_void,
                (buf.len() * std::mem::size_of::<u64>()) as u32,
                &mut needed,
            );
            if ok == 0 && needed as usize > buf.len() * 8 {
                buf.resize(((needed as usize) + 7) / 8, 0);
                ok = QueryServiceConfigW(
                    svc,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * std::mem::size_of::<u64>()) as u32,
                    &mut needed,
                );
            }
            if ok != 0 {
                let cfg = &*(buf.as_ptr() as *const QueryServiceConfigData);
                let cur_bin = wide_ptr_to_string(cfg.lpBinaryPathName);
                let cur_display = wide_ptr_to_string(cfg.lpDisplayName);
                path_same = normalize_bin_path(&cur_bin) == normalize_bin_path(&exe_str);
                need_config = !path_same
                    || cfg.dwStartType != SERVICE_AUTO_START
                    || cur_display != SERVICE_NAME;
            }
            if need_config {
                let bin = wide(&bin_path);
                let display = wide(SERVICE_NAME);
                let _ = ChangeServiceConfigW(
                    svc,
                    SERVICE_NO_CHANGE,
                    SERVICE_AUTO_START,
                    SERVICE_NO_CHANGE,
                    bin.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    display.as_ptr(),
                );
            }
            let mut status = ServiceStatus::default();
            let mut got_status = QueryServiceStatus(svc, &mut status) != 0;
            if got_status
                && !path_same
                && matches!(
                    status.dwCurrentState,
                    SERVICE_RUNNING | SERVICE_START_PENDING | SERVICE_STOP_PENDING
                )
            {
                if status.dwCurrentState != SERVICE_STOP_PENDING {
                    let mut ignored = ServiceStatus::default();
                    ControlService(svc, SERVICE_CONTROL_STOP, &mut ignored);
                }
                for _ in 0..250 {
                    std::thread::sleep(Duration::from_millis(100));
                    if QueryServiceStatus(svc, &mut status) == 0 {
                        break;
                    }
                    if status.dwCurrentState == SERVICE_STOPPED {
                        break;
                    }
                }
                got_status = QueryServiceStatus(svc, &mut status) != 0;
            }
            if !got_status || status.dwCurrentState == SERVICE_STOPPED {
                let _ = StartServiceW(svc, 0, std::ptr::null());
            }
            CloseServiceHandle(svc);
            CloseServiceHandle(scm);
        }
    }

    /// Mark the interactive GUI as open for the lifetime of this process.
    pub fn mark_gui_running() {
        let name = wide(GUI_MUTEX_NAME);
        unsafe {
            let _ = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        }
    }

    fn gui_running() -> bool {
        let name = wide(GUI_MUTEX_NAME);
        let h = unsafe { OpenMutexW(SYNCHRONIZE, 0, name.as_ptr()) };
        if h.is_null() {
            return false;
        }
        unsafe {
            CloseHandle(h);
        }
        true
    }

    extern "system" fn service_ctrl(
        control: u32,
        _event_type: u32,
        _event_data: *mut c_void,
        _context: *mut c_void,
    ) -> u32 {
        match control {
            SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
                STOP.store(true, Ordering::SeqCst);
                0
            }
            SERVICE_CONTROL_INTERROGATE => 0,
            _ => 0,
        }
    }

    fn report_status(handle: *mut c_void, state: u32, accepted: u32) {
        let mut status = ServiceStatus {
            dwServiceType: SERVICE_WIN32_OWN_PROCESS,
            dwCurrentState: state,
            dwControlsAccepted: accepted,
            ..ServiceStatus::default()
        };
        unsafe {
            SetServiceStatus(handle, &mut status);
        }
    }

    extern "system" fn service_main(_argc: u32, _argv: *mut *mut u16) {
        let name = wide(SERVICE_NAME);
        let handle = unsafe {
            RegisterServiceCtrlHandlerExW(
                name.as_ptr(),
                Some(service_ctrl),
                std::ptr::null_mut(),
            )
        };
        if handle.is_null() {
            return;
        }
        STOP.store(false, Ordering::SeqCst);
        report_status(
            handle,
            SERVICE_RUNNING,
            SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN,
        );
        service_loop();
        report_status(handle, SERVICE_STOPPED, 0);
    }

    struct UserSession {
        sid: String,
        root: *mut c_void,
        fs: super::filesync::State,
        last_cleanup: Option<Instant>,
        notice_cleared_off: bool,
    }

    impl Drop for UserSession {
        fn drop(&mut self) {
            if !self.root.is_null() {
                unsafe {
                    RegCloseKey(self.root);
                }
            }
        }
    }

    fn plausible_user_sid(sid: &str) -> bool {
        if sid.is_empty() || sid.starts_with('.') || sid.ends_with("_Classes") {
            return false;
        }
        !matches!(sid, "S-1-5-18" | "S-1-5-19" | "S-1-5-20")
    }

    fn list_user_sids() -> Vec<String> {
        let mut out = Vec::new();
        let mut index = 0u32;
        loop {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let r = unsafe {
                RegEnumKeyExW(
                    HKEY_USERS as *mut c_void,
                    index,
                    buf.as_mut_ptr(),
                    &mut len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if r != 0 {
                break;
            }
            index += 1;
            let sid = String::from_utf16_lossy(&buf[..len as usize]);
            if !plausible_user_sid(&sid) {
                continue;
            }
            if user_has_settings(&sid) {
                out.push(sid);
            }
        }
        out
    }

    fn user_has_settings(sid: &str) -> bool {
        let sub = wide(&format!("{}\\Software\\DSA Next", sid));
        let mut key: *mut c_void = std::ptr::null_mut();
        let r = unsafe {
            RegOpenKeyExW(
                HKEY_USERS as *mut c_void,
                sub.as_ptr(),
                0,
                KEY_READ,
                &mut key,
            )
        };
        if r != 0 || key.is_null() {
            return false;
        }
        unsafe {
            RegCloseKey(key);
        }
        true
    }

    fn open_user_root(sid: &str) -> Option<*mut c_void> {
        let sub = wide(sid);
        let mut key: *mut c_void = std::ptr::null_mut();
        let r = unsafe {
            RegOpenKeyExW(
                HKEY_USERS as *mut c_void,
                sub.as_ptr(),
                0,
                KEY_ALL_ACCESS,
                &mut key,
            )
        };
        if r == 0 && !key.is_null() {
            return Some(key);
        }
        let r = unsafe {
            RegOpenKeyExW(
                HKEY_USERS as *mut c_void,
                sub.as_ptr(),
                0,
                KEY_USER_RW,
                &mut key,
            )
        };
        if r == 0 && !key.is_null() {
            Some(key)
        } else {
            None
        }
    }

    fn service_loop() {
        let ctx = egui::Context::default();
        let mut sessions: Vec<UserSession> = Vec::new();
        let mut last_scan: Option<Instant> = None;
        let mut last_wsa_probe: Option<Instant> = None;
        let mut wsa_installed = false;

        while !STOP.load(Ordering::SeqCst) {
            if gui_running() {
                // DSA Next.exe is open and owns update checks / commands.
                sessions.clear();
                std::thread::sleep(Duration::from_millis(400));
                continue;
            }
            if last_scan.map_or(true, |t| t.elapsed() >= Duration::from_secs(2)) {
                last_scan = Some(Instant::now());
                let sids = list_user_sids();
                sessions.retain(|s| sids.iter().any(|x| x == &s.sid));
                for sid in sids {
                    if sessions.iter().any(|s| s.sid == sid) {
                        continue;
                    }
                    if let Some(root) = open_user_root(&sid) {
                        sessions.push(UserSession {
                            sid,
                            root,
                            fs: super::filesync::State::new(),
                            last_cleanup: None,
                            notice_cleared_off: false,
                        });
                    }
                }
            }
            if !sessions.is_empty()
                && last_wsa_probe.map_or(true, |t| t.elapsed() >= Duration::from_secs(5))
            {
                last_wsa_probe = Some(Instant::now());
                wsa_installed = super::wsa_check::is_installed();
            }
            for s in sessions.iter_mut() {
                super::update_bridge::set_user_root(s.root);
                let cfg = super::persist::load();
                s.fs.auto_update = cfg.auto_update;
                s.fs.auto_fix = cfg.auto_fix;
                s.fs.auto_fix_interval = cfg.auto_fix_interval;
                s.fs.wsa_installed = wsa_installed;
                let was_show = s.fs.show_me_update;
                s.fs.set_show_me_update(cfg.show_me_update);
                if cfg.show_me_update {
                    s.notice_cleared_off = false;
                } else if !s.notice_cleared_off || was_show {
                    super::update_bridge::clear_notice();
                    s.notice_cleared_off = true;
                }
                s.fs.tick(&ctx);
                if cfg.auto_cleanup
                    && s.last_cleanup
                        .map_or(true, |t| t.elapsed() >= Duration::from_secs(5))
                {
                    s.last_cleanup = Some(Instant::now());
                    let age =
                        Duration::from_secs_f32((cfg.auto_cleanup_interval * 60.0).max(1.0));
                    let _ = s.fs.cleanup_backup_files(Some(age));
                }
                super::update_bridge::clear_user_root();
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}

// ---------------------------------------------------------------------------
// File sync: manifest.json check, missing/invalid/update file detection,
// WinHTTP downloads, RSA certificate signature verification, 7z extraction
// and package install destination root.
// ---------------------------------------------------------------------------
mod filesync {
    use eframe::egui;
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Seek, SeekFrom, Write};
    #[cfg(target_os = "windows")]
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex, OnceLock};
    use std::thread;
    use std::time::{Duration, Instant};

    /// Default manifest location; override with the `ManifestUrl` key in
    /// `dsa-next-state.json` to host DSA Next files yourself.
    const DEFAULT_MANIFEST_URL: &str =
        "https://raw.githubusercontent.com/DSA-Next/dsa-next-file-host/main/manifest.json";

    pub fn manifest_url() -> String {
        super::dsa_state::get("ManifestUrl")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_MANIFEST_URL.to_string())
    }
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// Number of resumable chunks every manifest file is split into. The
    /// chunks are downloaded directly into the destination folder and combined
    /// there after completion.
    const PARTS_PER_FILE: usize = 10;

    /// Remove legacy local workspace/cache files left by older builds.
    /// Verification results must live in memory only, never in a disk cache.
    fn cleanup_legacy_partial() {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let cache = base.join("DSA Next").join("cache");
        let _ = fs::remove_dir_all(cache.join("partial"));
        let _ = fs::remove_file(cache.join("installed_meta.tsv"));
        let _ = fs::remove_file(cache.join("installed_meta.tsv.tmp"));
        // Manifest JSON is kept in memory only; remove any legacy disk cache.
        let _ = fs::remove_file(cache.join("manifest.json"));
        let _ = fs::remove_file(cache.join("manifest.json.tmp"));
    }

    fn part_path(parent: &Path, file_name: &str, part_no: usize) -> PathBuf {
        parent.join(format!("{}.part{}", file_name, part_no))
    }

    fn cleanup_part_files(parent: &Path, file_name: &str) {
        for part_no in 1..=PARTS_PER_FILE {
            let _ = fs::remove_file(part_path(parent, file_name, part_no));
        }
    }

    /// Temporary 7z archive name used only while decompressing the combined
    /// destination file back into the destination.
    fn archive_7z_path(parent: &Path, file_name: &str) -> PathBuf {
        parent.join(format!("{}.7z", file_name))
    }

    /// Temporary combined container downloaded from the 10 parts. It holds the
    /// signed outer footer until verification passes, then its footer is
    /// stripped before 7z extracts the original file.
    fn combined_container_path(parent: &Path, file_name: &str) -> PathBuf {
        parent.join(format!("{}.combined.7z", file_name))
    }

    /// Previous installed file kept as `<file>.bak` after a verified update.
    fn backup_path(parent: &Path, file_name: &str) -> PathBuf {
        parent.join(format!("{}.bak", file_name))
    }

    fn cleanup_temp_archives(parent: &Path, file_name: &str) {
        let _ = fs::remove_file(archive_7z_path(parent, file_name));
        let _ = fs::remove_file(combined_container_path(parent, file_name));
    }

    fn backup_creation_times() -> &'static Mutex<HashMap<PathBuf, Instant>> {
        static TIMES: OnceLock<Mutex<HashMap<PathBuf, Instant>>> = OnceLock::new();
        TIMES.get_or_init(|| Mutex::new(HashMap::new()))
    }

    /// Record when an update created `<file>.bak` so Auto Cleanup waits the
    /// full configured interval from the update, not from the old file's mtime.
    fn mark_backup_created(path: &Path) {
        if let Ok(mut g) = backup_creation_times().lock() {
            g.insert(path.to_path_buf(), Instant::now());
        }
    }

    fn forget_backup(path: &Path) {
        if let Ok(mut g) = backup_creation_times().lock() {
            g.remove(path);
        }
    }

    /// Delete `<file>.bak` update backups under `root`. When `min_age` is set,
    /// only backups at least that old are removed; `None` removes all of them.
    fn cleanup_bak_files(root: &Path, min_age: Option<Duration>) -> usize {
        let mut deleted = 0usize;
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(md) = fs::symlink_metadata(&path) else {
                    continue;
                };
                let ft = md.file_type();
                if ft.is_dir() {
                    if !ft.is_symlink() {
                        stack.push(path);
                    }
                    continue;
                }
                if !ft.is_file() {
                    continue;
                }
                let is_bak = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_ascii_lowercase().ends_with(".bak"));
                if !is_bak {
                    continue;
                }
                if let Some(age) = min_age {
                    let created = if let Ok(mut g) = backup_creation_times().lock() {
                        *g.entry(path.clone()).or_insert_with(Instant::now)
                    } else {
                        continue;
                    };
                    if created.elapsed() < age {
                        continue;
                    }
                }
                if fs::remove_file(&path).is_ok() {
                    forget_backup(&path);
                    deleted += 1;
                }
            }
        }
        deleted
    }

    // -----------------------------------------------------------------------
    // Embedded code-signing certificate and RSA signature verification.
    // -----------------------------------------------------------------------
    #[allow(dead_code)]
    const SIGNING_SCHEME: &str = "dsa-next-file-v2";
    const OUTER_SCHEME: &str = "dsa-next-outer-v1";
    const INNER_SCHEME: &str = "dsa-next-inner-v1";
    const OUTER_MAGIC: &[u8; 8] = b"DSANEXTO";
    const INNER_MAGIC: &[u8; 8] = b"DSANEXTI";
    // File-level signed container footers (minimal metadata, no hashes/sigs in JSON).
    const FILE_OUTER_MAGIC: &[u8; 8] = b"WSANXTF2";
    const FILE_INNER_MAGIC: &[u8; 8] = b"WSANXTF1";
    const RSA_SIGNATURE_SIZE: usize = 384;
    const MAX_FOOTER_METADATA_SIZE: usize = 1024 * 1024;
    const SIGNATURE_ALGORITHM: &str = "RSA-SHA256";
    const SIGNING_CERT_SHA256: &str =
        "ada8ed0e09111719af946a8544352a015a3884fab83a169050007f7b17e0ec01";
    const SIGNING_CERT_DER_B64: &str = "MIIENjCCAp6gAwIBAgIQQCkvoX481b5G0J6zKeGGxjANBgkqhkiG9w0BAQsFADAzMRswGQYDVQQKDBJXU0EgTmV4dCBQdWJsaXNoZXIxFDASBgNVBAMMC0N5YmVyIEJ1ZGR5MB4XDTI2MTIyMzA1MzkwOVoXDTM2MTIyMzA1NDkwOFowMzEbMBkGA1UECgwSV1NBIE5leHQgUHVibGlzaGVyMRQwEgYDVQQDDAtDeWJlciBCdWRkeTCCAaIwDQYJKoZIhvcNAQEBBQADggGPADCCAYoCggGBAL6apFR74fgOXswFUzbwlA4QG7QzOIhI1bnDkaUqGkTRGcNYS5ZqCwbPFSqma64YsOGoQPx8aoCX0AwxLVDSrbtwQFgC4fKkXtafmhaSt/woKz5/N0w5hNnFW/LoH31aP+42oLSZFKFY+8ovYjODjQGUrDclmLb3FHPY0Ryu+S/1sZqJY5hfmzTfo9bZdcBNZkznKvXgCzXvFBhBdMYTbVG7MLB2EKgam9KScSI6HhmHhpYrx7vkGNqwrRRA/Ci2MIooIluZVp6LBmt/siTHUo7PWf1bxKukn/LXFuXu7w0MICKUGJDn59fslQIJ3BQxVQH7y2uBMxK+zYcmuWmcyYdpBLwFAxdBlMZU9dX5UKRWGnvItZhNIwWUKNqd+4dCGV14TJyxcTLtC4czNvcjdAkR0C9IacEYEoa5x2zmAwv0tGG95qGIA9BAKNCcfDSNbytvT6CQxcfO4+umtHL35cLcJwXSgTRJRs1jHQGTnada5SbDzQJqQEpf36OFUqkdWQIDAQABo0YwRDAOBgNVHQ8BAf8EBAMCB4AwEwYDVR0lBAwwCgYIKwYBBQUHAwMwHQYDVR0OBBYEFMDJtFY5+U/jYc3Q5C8f2TkTnmmUMA0GCSqGSIb3DQEBCwUAA4IBgQAAvCc5kKtvMUgXW5aM0MiP+glr5vH1H2RrgcfPWCki/rJwuHForcxBjm9A0lsbav0ZYwhb8w/2YufKNbYBXNiw0kYjLyJp9dMBn+r3/5T8Acqzy8xWjgvvQi25pr2TfmDH/vTdwqij0ZF+iPs6sF1Hk8/yduqOdC7Iq5CtD5Hw91IJsdXKBP/IHpDGgnUVP6ABOkiX2JqjurRMtP95ng3eNyk9bSAuqgmXulzvf4Dpqn0a0cq3RecwDFh6cHELcVc0SoAouPBBDoHZcIkfm1b+6iwcLPsYJlf5/HZVU6CsyEA8AS2aZw1LXUQq9VBHLhtO808OIIU0L6+RueVF9V4BSACMAtfdb/Pn/T8c4j01WPoDtSzVZkpCDGlZUo8TloWQz4TV1cy3GX8DHrgRAWrO/Sj0lYhr7W4E404wmG0IlAU/Z0GTUXoOmEq8SBjLv9ly/CM6XkR8scFXFkc9uIvS09C/mWrpml7dYeO1SOB/WIFgi3DdBZzy/HcDyjjEQNo=";

    fn b64_decode(input: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(input.len() * 3 / 4);
        let mut buf = 0u32;
        let mut bits = 0u32;
        for b in input.bytes() {
            if b.is_ascii_whitespace() || b == b'=' {
                continue;
            }
            let val = match b {
                b'A'..=b'Z' => (b - b'A') as u32,
                b'a'..=b'z' => (b - b'a' + 26) as u32,
                b'0'..=b'9' => (b - b'0' + 52) as u32,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            buf = (buf << 6) | val;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((buf >> bits) as u8);
                buf &= (1u32 << bits) - 1;
            }
        }
        if bits >= 6 {
            return None;
        }
        Some(out)
    }

    mod codesign {
        use super::*;
        use std::ptr;

        const BCRYPT_PAD_PKCS1: u32 = 0x0000_0002;
        const BCRYPT_RSAPUBLIC_MAGIC: u32 = 0x3141_5352; // "RSA1"

        #[repr(C)]
        struct RsaKeyBlob {
            magic: u32,
            bit_length: u32,
            cb_public_exp: u32,
            cb_modulus: u32,
            cb_prime1: u32,
            cb_prime2: u32,
        }

        #[repr(C)]
        struct Pkcs1PaddingInfo {
            psz_alg_id: *const u16,
        }

        #[cfg(target_os = "windows")]
#[link(name = "bcrypt")]
        extern "system" {
            fn BCryptOpenAlgorithmProvider(
                ph_algorithm: *mut *mut c_void,
                psz_algorithm: *const u16,
                psz_implementation: *const u16,
                dw_flags: u32,
            ) -> i32;
            fn BCryptImportKeyPair(
                h_algorithm: *mut c_void,
                h_import_key: *mut c_void,
                psz_blob_type: *const u16,
                ph_key: *mut *mut c_void,
                pb_input: *const u8,
                cb_input: u32,
                dw_flags: u32,
            ) -> i32;
            fn BCryptVerifySignature(
                h_key: *mut c_void,
                p_padding_info: *const c_void,
                pb_hash: *const u8,
                cb_hash: u32,
                pb_signature: *const u8,
                cb_signature: u32,
                dw_flags: u32,
            ) -> i32;
            fn BCryptCloseAlgorithmProvider(h_algorithm: *mut c_void, dw_flags: u32) -> i32;
        }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
        struct VerifyKey {
            _alg: *mut c_void,
            key: *mut c_void,
        }
        unsafe impl Send for VerifyKey {}
        unsafe impl Sync for VerifyKey {}

        static VERIFY_KEY: OnceLock<Option<VerifyKey>> = OnceLock::new();

        fn wide(s: &str) -> Vec<u16> {
            s.encode_utf16().chain(std::iter::once(0)).collect()
        }

        fn der_tlv<'a>(data: &'a [u8], pos: &mut usize) -> Option<(u8, &'a [u8])> {
            let tag = *data.get(*pos)?;
            *pos += 1;
            let first = *data.get(*pos)?;
            *pos += 1;
            let len = if first & 0x80 == 0 {
                first as usize
            } else {
                let n = (first & 0x7f) as usize;
                if n == 0 || n > 4 {
                    return None;
                }
                let mut l = 0usize;
                for _ in 0..n {
                    l = (l << 8) | *data.get(*pos)? as usize;
                    *pos += 1;
                }
                l
            };
            let end = pos.checked_add(len)?;
            if end > data.len() {
                return None;
            }
            let content = &data[*pos..end];
            *pos = end;
            Some((tag, content))
        }

        fn positive_integer(bytes: &[u8]) -> &[u8] {
            if bytes.len() > 1 && bytes[0] == 0 {
                &bytes[1..]
            } else {
                bytes
            }
        }

        fn cert_rsa_public(cert: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
            let mut pos = 0;
            let (tag, cert_seq) = der_tlv(cert, &mut pos)?;
            if tag != 0x30 {
                return None;
            }
            let mut p = 0;
            let (tag, tbs) = der_tlv(cert_seq, &mut p)?;
            if tag != 0x30 {
                return None;
            }
            let mut q = 0;
            let mut field = 0usize;
            let mut spki: Option<&[u8]> = None;
            while q < tbs.len() {
                let (tag, content) = der_tlv(tbs, &mut q)?;
                if field == 0 && tag == 0xA0 {
                    continue;
                }
                if field == 5 {
                    if tag == 0x30 {
                        spki = Some(content);
                    }
                    break;
                }
                field += 1;
            }
            let spki = spki?;
            let mut r = 0;
            let (tag, _alg_seq) = der_tlv(spki, &mut r)?;
            if tag != 0x30 {
                return None;
            }
            let (tag, bit_string) = der_tlv(spki, &mut r)?;
            if tag != 0x03 || bit_string.is_empty() || bit_string[0] != 0 {
                return None;
            }
            let key_der = &bit_string[1..];
            let mut k = 0;
            let (tag, key_seq) = der_tlv(key_der, &mut k)?;
            if tag != 0x30 {
                return None;
            }
            let mut m = 0;
            let (tag, modulus) = der_tlv(key_seq, &mut m)?;
            if tag != 0x02 {
                return None;
            }
            let (tag, exponent) = der_tlv(key_seq, &mut m)?;
            if tag != 0x02 {
                return None;
            }
            let modulus = positive_integer(modulus);
            let exponent = positive_integer(exponent);
            if modulus.is_empty() || exponent.is_empty() {
                return None;
            }
            Some((exponent.to_vec(), modulus.to_vec()))
        }

        fn init_verify_key() -> Option<VerifyKey> {
            let cert = b64_decode(super::SIGNING_CERT_DER_B64)?;
            let mut hasher = Sha256::new();
            hasher.update(&cert);
            let fp = hex(&hasher.finalize());
            if !fp.eq_ignore_ascii_case(super::SIGNING_CERT_SHA256) {
                return None;
            }
            let (exponent, modulus) = cert_rsa_public(&cert)?;
            let top_bits = 8 - modulus[0].leading_zeros() as usize;
            let bit_length = ((modulus.len() - 1) * 8 + top_bits) as u32;
            let header = RsaKeyBlob {
                magic: BCRYPT_RSAPUBLIC_MAGIC,
                bit_length,
                cb_public_exp: exponent.len() as u32,
                cb_modulus: modulus.len() as u32,
                cb_prime1: 0,
                cb_prime2: 0,
            };
            let mut blob = Vec::with_capacity(24 + exponent.len() + modulus.len());
            // SAFETY: RsaKeyBlob is `#[repr(C)]` and only contains u32 fields.
            let header_bytes = unsafe {
                std::slice::from_raw_parts(
                    (&header as *const RsaKeyBlob) as *const u8,
                    std::mem::size_of::<RsaKeyBlob>(),
                )
            };
            blob.extend_from_slice(header_bytes);
            blob.extend_from_slice(&exponent);
            blob.extend_from_slice(&modulus);
            let alg_name = wide("RSA");
            let blob_name = wide("RSAPUBLICBLOB");
            let mut alg: *mut c_void = ptr::null_mut();
            let status = unsafe {
                BCryptOpenAlgorithmProvider(&mut alg, alg_name.as_ptr(), ptr::null(), 0)
            };
            if status < 0 || alg.is_null() {
                return None;
            }
            let mut key: *mut c_void = ptr::null_mut();
            let status = unsafe {
                BCryptImportKeyPair(
                    alg,
                    ptr::null_mut(),
                    blob_name.as_ptr(),
                    &mut key,
                    blob.as_ptr(),
                    blob.len() as u32,
                    0,
                )
            };
            if status < 0 || key.is_null() {
                unsafe {
                    BCryptCloseAlgorithmProvider(alg, 0);
                }
                return None;
            }
            Some(VerifyKey { _alg: alg, key })
        }

        pub(super) fn verify_rsa_sha256_digest(digest: &[u8], signature: &[u8]) -> bool {
            if digest.len() != 32 || signature.len() != super::RSA_SIGNATURE_SIZE {
                return false;
            }
            let Some(vk) = VERIFY_KEY.get_or_init(init_verify_key).as_ref() else {
                return false;
            };
            let alg = wide("SHA256");
            let pad = Pkcs1PaddingInfo {
                psz_alg_id: alg.as_ptr(),
            };
            let status = unsafe {
                BCryptVerifySignature(
                    vk.key,
                    (&pad as *const Pkcs1PaddingInfo) as *const c_void,
                    digest.as_ptr(),
                    digest.len() as u32,
                    signature.as_ptr(),
                    signature.len() as u32,
                    BCRYPT_PAD_PKCS1,
                )
            };
            status == 0
        }

        #[allow(dead_code)]
        pub(super) fn verify_rsa_sha256(message: &[u8], signature: &[u8]) -> bool {
            if signature.is_empty() {
                return false;
            }
            let mut hasher = Sha256::new();
            hasher.update(message);
            let digest = hasher.finalize();
            verify_rsa_sha256_digest(&digest, signature)
        }
    }

    // -----------------------------------------------------------------------
    // Minimal JSON parser (manifest only; avoids adding a crate dependency).
    // -----------------------------------------------------------------------
    enum Json {
        Null,
        Bool(bool),
        Num(String),
        Str(String),
        Arr(Vec<Json>),
        Obj(Vec<(String, Json)>),
    }

    struct JsonParser<'a> {
        b: &'a [u8],
        i: usize,
    }

    impl<'a> JsonParser<'a> {
        fn new(s: &'a str) -> Self {
            Self {
                b: s.as_bytes(),
                i: 0,
            }
        }
        fn ws(&mut self) {
            while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
                self.i += 1;
            }
        }
        fn value(&mut self) -> Result<Json, String> {
            self.ws();
            let c = *self.b.get(self.i).ok_or_else(|| "unexpected end of JSON".to_string())?;
            match c {
                b'{' => self.object(),
                b'[' => self.array(),
                b'"' => self.string().map(Json::Str),
                b't' => {
                    self.literal("true")?;
                    Ok(Json::Bool(true))
                }
                b'f' => {
                    self.literal("false")?;
                    Ok(Json::Bool(false))
                }
                b'n' => {
                    self.literal("null")?;
                    Ok(Json::Null)
                }
                b'-' | b'0'..=b'9' => self.number(),
                _ => Err(format!("unexpected JSON byte {}", c)),
            }
        }
        fn literal(&mut self, lit: &str) -> Result<(), String> {
            if self.b.get(self.i..self.i + lit.len()).is_some_and(|s| s == lit.as_bytes()) {
                self.i += lit.len();
                Ok(())
            } else {
                Err(format!("expected {}", lit))
            }
        }
        fn string(&mut self) -> Result<String, String> {
            if self.b.get(self.i) != Some(&b'"') {
                return Err("expected string".into());
            }
            self.i += 1;
            let mut out = String::new();
            let mut start = self.i;
            while self.i < self.b.len() {
                let c = self.b[self.i];
                if c == b'"' {
                    if self.i > start {
                        out.push_str(&String::from_utf8_lossy(&self.b[start..self.i]));
                    }
                    self.i += 1;
                    return Ok(out);
                }
                if c == b'\\' {
                    if self.i > start {
                        out.push_str(&String::from_utf8_lossy(&self.b[start..self.i]));
                    }
                    self.i += 1;
                    let e = *self.b.get(self.i).ok_or_else(|| "bad escape".to_string())?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let mut ch = hi as u32;
                            if (0xD800..=0xDBFF).contains(&hi) {
                                if self.b.get(self.i) == Some(&b'\\')
                                    && self.b.get(self.i + 1) == Some(&b'u')
                                {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if (0xDC00..=0xDFFF).contains(&lo) {
                                        ch = 0x10000
                                            + (((hi - 0xD800) as u32) << 10)
                                            + (lo - 0xDC00) as u32;
                                    }
                                }
                            }
                            if let Some(c) = char::from_u32(ch) {
                                out.push(c);
                            }
                        }
                        _ => return Err("bad escape".into()),
                    }
                    start = self.i;
                } else if c < 0x20 {
                    return Err("control character in JSON string".into());
                } else {
                    self.i += 1;
                }
            }
            Err("unterminated JSON string".into())
        }
        fn hex4(&mut self) -> Result<u16, String> {
            if self.i + 4 > self.b.len() {
                return Err("short unicode escape".into());
            }
            let s = std::str::from_utf8(&self.b[self.i..self.i + 4])
                .map_err(|_| "bad unicode escape".to_string())?;
            let v = u16::from_str_radix(s, 16).map_err(|_| "bad unicode escape".to_string())?;
            self.i += 4;
            Ok(v)
        }
        fn number(&mut self) -> Result<Json, String> {
            let start = self.i;
            if self.b.get(self.i) == Some(&b'-') {
                self.i += 1;
            }
            while self.i < self.b.len()
                && matches!(
                    self.b[self.i],
                    b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'
                )
            {
                self.i += 1;
            }
            let s = std::str::from_utf8(&self.b[start..self.i])
                .map_err(|_| "bad number".to_string())?
                .to_string();
            Ok(Json::Num(s))
        }
        fn array(&mut self) -> Result<Json, String> {
            self.i += 1;
            let mut out = Vec::new();
            loop {
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(out));
                }
                out.push(self.value()?);
                self.ws();
                match self.b.get(self.i) {
                    Some(b',') => self.i += 1,
                    Some(b']') => {
                        self.i += 1;
                        return Ok(Json::Arr(out));
                    }
                    _ => return Err("expected ',' or ']'".into()),
                }
            }
        }
        fn object(&mut self) -> Result<Json, String> {
            self.i += 1;
            let mut out = Vec::new();
            loop {
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(out));
                }
                let key = self.string()?;
                self.ws();
                if self.b.get(self.i) != Some(&b':') {
                    return Err("expected ':'".into());
                }
                self.i += 1;
                let val = self.value()?;
                out.push((key, val));
                self.ws();
                match self.b.get(self.i) {
                    Some(b',') => self.i += 1,
                    Some(b'}') => {
                        self.i += 1;
                        return Ok(Json::Obj(out));
                    }
                    _ => return Err("expected ',' or '}'".into()),
                }
            }
        }
    }

    fn parse_json(s: &str) -> Result<Json, String> {
        let mut p = JsonParser::new(s);
        let v = p.value()?;
        p.ws();
        if p.i != p.b.len() {
            return Err("trailing JSON data".into());
        }
        Ok(v)
    }

    fn jget<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
        obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    fn jstr(obj: &[(String, Json)], key: &str) -> Option<String> {
        match jget(obj, key) {
            Some(Json::Str(s)) => Some(s.clone()),
            _ => None,
        }
    }
    fn ju64(obj: &[(String, Json)], key: &str) -> Option<u64> {
        match jget(obj, key) {
            Some(Json::Num(s)) => s.parse::<u64>().ok(),
            _ => None,
        }
    }

    /// Fallback snooze duration when the manifest omits or invalidates
    /// `update_duration`: 24 hours (matches DsaNext's built-in default).
    pub const DEFAULT_UPDATE_DURATION_SECS: u64 = 24 * 60 * 60;

    /// Parse top-level `update_duration`: bare integer = seconds, `M` / `m`
    /// suffix = minutes, `H` / `h` suffix = hours (`S` / `s` = seconds).
    /// Invalid, zero or overflowing values return None so callers fall back to
    /// the 24-hour default.
    fn parse_update_duration_text(raw: &str) -> Option<u64> {
        let s = raw.trim();
        if s.is_empty() {
            return None;
        }
        let (digits, mult) = match s.as_bytes().last().copied() {
            Some(b'H') | Some(b'h') => (&s[..s.len() - 1], 3600u64),
            Some(b'M') | Some(b'm') => (&s[..s.len() - 1], 60u64),
            Some(b'S') | Some(b's') => (&s[..s.len() - 1], 1u64),
            _ => (s, 1u64),
        };
        let digits = digits.trim();
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let value = digits.parse::<u64>().ok()?;
        if value == 0 {
            return None;
        }
        value.checked_mul(mult)
    }

    fn parse_update_duration(obj: &[(String, Json)]) -> u64 {
        let raw = match jget(obj, "update_duration").or_else(|| jget(obj, "duration")) {
            Some(Json::Str(s)) => Some(s.as_str()),
            Some(Json::Num(s)) => Some(s.as_str()),
            _ => None,
        };
        raw.and_then(parse_update_duration_text)
            .unwrap_or(DEFAULT_UPDATE_DURATION_SECS)
    }

    #[derive(Clone)]
    pub struct ManifestFile {
        pub name: String,
        pub path: String,
        pub url: String,
        pub destination_path: String,
        pub version: String,
        pub product_version: String,
        pub modified_at: u64,
        #[allow(dead_code)]
        pub compression: String,
        pub archive_size: u64,
        pub archive_sha256: String,
        pub size: u64,
        pub sha256: String,
        pub metadata_signature: Vec<u8>,
        pub content_signature: Vec<u8>,
        pub v3_container: bool,
        /// New minimal manifest entry whose payload carries file-level
        /// signatures in its own footers (no hashes/signatures in JSON).
        pub file_signed: bool,
        pub signature_ok: bool,
        /// Signed outer-footer critical flag mirrored from the manifest entry
        /// (legacy entries without the field default to non-critical).
        pub critical: bool,
    }

    #[derive(Clone)]
    pub struct Manifest {
        pub destination_path: String,
        /// Optional top-level update message shown in DsaNext's embedded
        /// update dialog; read from manifest JSON `update_message` (fallback
        /// legacy `message`).
        pub update_message: String,
        /// Optional top-level statement shown for same-version fix updates
        /// (`update_fix_message`, fallback `fix_message`).
        pub update_fix_message: String,
        /// Optional top-level build kind: "fix" or "release".
        pub update_kind: String,
        /// Snooze duration in seconds parsed from top-level `update_duration`
        /// (bare integer = seconds, `M` = minutes, `H` = hours; default 24h).
        pub update_duration: u64,
        /// Optional top-level path -> SHA-256 of the payload bytes (before
        /// the signed footer) for hash-based update change detection. Never
        /// used for authenticity: each payload carries its own signed footer.
        pub payload_hashes: HashMap<String, String>,
        pub files: Vec<ManifestFile>,
    }

    impl Manifest {
        /// Update statement shown to the user for available updates. Fix
        /// builds (or same-version hash changes) use the fix statement when
        /// present; everything else uses the regular update statement.
        pub fn update_statement(&self, fix_only: bool) -> &str {
            if fix_only || self.update_kind == "fix" {
                if !self.update_fix_message.is_empty() {
                    return self.update_fix_message.as_str();
                }
                if !self.update_message.is_empty() {
                    return self.update_message.as_str();
                }
            }
            if !self.update_message.is_empty() {
                self.update_message.as_str()
            } else {
                self.update_fix_message.as_str()
            }
        }
    }

    fn outer_canonical(
        destination_path: &str,
        path: &str,
        version: &str,
        product_version: &str,
        compression: &str,
        size: u64,
        critical: Option<bool>,
    ) -> String {
        let mut s = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            OUTER_SCHEME,
            destination_path,
            path,
            version,
            product_version,
            compression,
            size
        );
        if let Some(c) = critical {
            s.push('\n');
            s.push_str(if c { "true" } else { "false" });
        }
        s
    }

    fn inner_canonical(
        destination_path: &str,
        path: &str,
        version: &str,
        size: u64,
    ) -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            INNER_SCHEME, destination_path, path, version, "none", size
        )
    }

    #[allow(dead_code)]
    fn signing_payload(destination_path: &str, f: &ManifestFile) -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
            SIGNING_SCHEME,
            destination_path,
            f.path,
            f.modified_at,
            f.compression,
            f.archive_size,
            f.archive_sha256.to_ascii_lowercase(),
            f.size,
            f.sha256.to_ascii_lowercase()
        )
    }

    /// Parse any signed manifest dialect (v2 hash/signature entries or v3
    /// dual-signed container entries). Manifest version/scheme fields are
    /// informational only; each entry is authenticated by RSA-SHA256 with the
    /// embedded code-signing certificate.
    fn parse_manifest(text: &str) -> Result<Manifest, String> {
        let root = parse_json(text)?;
        let Json::Obj(obj) = root else {
            return Err("manifest root is not an object".into());
        };
        let destination_path =
            jstr(&obj, "destination_path").unwrap_or_else(|| "/".to_string());
        let update_message = jstr(&obj, "update_message")
            .or_else(|| jstr(&obj, "message"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let update_fix_message = jstr(&obj, "update_fix_message")
            .or_else(|| jstr(&obj, "fix_message"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let update_kind = jstr(&obj, "update_kind")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let mut payload_hashes: HashMap<String, String> = HashMap::new();
        if let Some(Json::Obj(ph)) = jget(&obj, "payload_hashes") {
            for (key, value) in ph {
                if let Json::Str(s) = value {
                    let hash = s.trim().to_ascii_lowercase();
                    if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                        let rel = key.replace('\\', "/").trim_start_matches('/').to_string();
                        payload_hashes.insert(rel, hash);
                    }
                }
            }
        }
        let update_duration = parse_update_duration(&obj);
        let Some(Json::Arr(arr)) = jget(&obj, "files") else {
            return Err("manifest.files is missing".into());
        };
        let mut files = Vec::with_capacity(arr.len());
        for item in arr {
            let Json::Obj(fo) = item else {
                continue;
            };
            let path = jstr(fo, "path").unwrap_or_default();
            let url = jstr(fo, "url").unwrap_or_default();
            if path.is_empty() || url.is_empty() {
                continue;
            }
            let name = jstr(fo, "name").unwrap_or_else(|| {
                path.rsplit('/').next().unwrap_or(path.as_str()).to_string()
            });
            let has_v3 = jget(fo, "metadata_signature").is_some()
                || jget(fo, "content_signature").is_some();
            let has_v2 = jget(fo, "signature").is_some()
                || jget(fo, "sha256").is_some()
                || jget(fo, "archive_sha256").is_some();
            let has_version = jstr(fo, "version").map(|v| !v.is_empty()).unwrap_or(false);
            if has_v3 {
                let version = jstr(fo, "version").unwrap_or_default();
                if version.is_empty() {
                    return Err(format!("missing version for {}", path));
                }
                let product_version = jstr(fo, "product_version").unwrap_or_default();
                if product_version.is_empty() {
                    return Err(format!("missing product_version for {}", path));
                }
                let compression =
                    jstr(fo, "compression").unwrap_or_else(|| "7z".to_string());
                let Some(archive_size) = ju64(fo, "archive_size") else {
                    return Err(format!("missing archive_size for {}", path));
                };
                if archive_size == 0 {
                    return Err(format!("invalid archive_size for {}", path));
                }
                let Some(size) = ju64(fo, "size") else {
                    return Err(format!("missing size for {}", path));
                };
                let meta_sig_b64 = jstr(fo, "metadata_signature").unwrap_or_default();
                let Some(metadata_signature) = b64_decode(&meta_sig_b64) else {
                    return Err(format!(
                        "invalid metadata signature encoding for {}",
                        path
                    ));
                };
                let content_sig_b64 = jstr(fo, "content_signature").unwrap_or_default();
                let Some(content_signature) = b64_decode(&content_sig_b64) else {
                    return Err(format!(
                        "invalid content signature encoding for {}",
                        path
                    ));
                };
                if metadata_signature.len() != RSA_SIGNATURE_SIZE
                    || content_signature.len() != RSA_SIGNATURE_SIZE
                {
                    return Err(format!("invalid signature length for {}", path));
                }
                let file = ManifestFile {
                    name,
                    path,
                    url,
                    destination_path: destination_path.clone(),
                    version,
                    product_version,
                    modified_at: 0,
                    compression,
                    archive_size,
                    archive_sha256: String::new(),
                    size,
                    sha256: String::new(),
                    metadata_signature,
                    content_signature,
                    v3_container: true,
                    file_signed: false,
                    // Legacy manifest-metadata signatures are not file-level
                    // signatures. Never mark legacy entries verified/signed.
                    signature_ok: false,
                    critical: false,
                };
                files.push(file);
            } else if has_v2 || !has_version {
                let compression =
                    jstr(fo, "compression").unwrap_or_else(|| "7z".to_string());
                // Modification dates are optional/removed from the manifest
                // format; legacy entries without one are still valid.
                let modified_at = ju64(fo, "modified_at").unwrap_or(0);
                let file = ManifestFile {
                    name,
                    path,
                    url,
                    destination_path: destination_path.clone(),
                    version: String::new(),
                    product_version: String::new(),
                    modified_at,
                    compression,
                    archive_size: ju64(fo, "archive_size").unwrap_or(0),
                    archive_sha256: jstr(fo, "archive_sha256")
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                    size: ju64(fo, "size").unwrap_or(0),
                    sha256: jstr(fo, "sha256")
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                    metadata_signature: Vec::new(),
                    content_signature: Vec::new(),
                    v3_container: false,
                    file_signed: false,
                    // Legacy manifest hash/signature entries are never treated
                    // as file-signed or verified.
                    signature_ok: false,
                    critical: false,
                };
                files.push(file);
            } else {
                // Minimal file-signed entry: no manifest hashes or signatures.
                // Authenticity comes from the file's own signed inner/outer
                // footers verified against the embedded public certificate.
                let version = jstr(fo, "version").unwrap_or_default();
                if version.is_empty() {
                    return Err(format!("missing version for {}", path));
                }
                let product_version = jstr(fo, "product_version")
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        jstr(&obj, "wsa_build").filter(|s| !s.is_empty())
                    })
                    .unwrap_or_default();
                if product_version.is_empty() {
                    return Err(format!("missing product_version for {}", path));
                }
                let compression = jstr(fo, "compression")
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "7z".to_string());
                if compression != "7z" {
                    return Err(format!(
                        "unsupported compression '{}' for {}",
                        compression, path
                    ));
                }
                let Some(archive_size) = ju64(fo, "archive_size") else {
                    return Err(format!("missing archive_size for {}", path));
                };
                if archive_size == 0 {
                    return Err(format!("invalid archive_size for {}", path));
                }
                let Some(size) = ju64(fo, "size") else {
                    return Err(format!("missing size for {}", path));
                };
                let critical = match jget(fo, "critical") {
                    Some(Json::Bool(b)) => *b,
                    Some(_) => {
                        return Err(format!("invalid critical flag for {}", path));
                    }
                    None => false,
                };
                files.push(ManifestFile {
                    name,
                    path,
                    url,
                    destination_path: destination_path.clone(),
                    version,
                    product_version,
                    modified_at: 0,
                    compression,
                    archive_size,
                    archive_sha256: String::new(),
                    size,
                    sha256: String::new(),
                    metadata_signature: Vec::new(),
                    content_signature: Vec::new(),
                    v3_container: false,
                    file_signed: true,
                    signature_ok: true,
                    critical,
                });
            }
        }
        if files.is_empty() {
            return Err("manifest contains no files".into());
        }
        Ok(Manifest {
            destination_path,
            update_message,
            update_fix_message,
            update_kind,
            update_duration,
            payload_hashes,
            files,
        })
    }

    // -----------------------------------------------------------------------
    // SHA-256 (stdlib only).
    // -----------------------------------------------------------------------
    struct Sha256 {
        state: [u32; 8],
        buf: [u8; 64],
        buf_len: usize,
        total: u64,
    }

    impl Sha256 {
        fn new() -> Self {
            Self {
                state: [
                    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                    0x1f83d9ab, 0x5be0cd19,
                ],
                buf: [0u8; 64],
                buf_len: 0,
                total: 0,
            }
        }
        fn compress(&mut self, block: &[u8; 64]) {
            const K: [u32; 64] = [
                0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
                0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
                0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
                0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
                0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
                0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
                0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
                0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
                0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
                0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
                0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
            ];
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    block[i * 4],
                    block[i * 4 + 1],
                    block[i * 4 + 2],
                    block[i * 4 + 3],
                ]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7)
                    ^ w[i - 15].rotate_right(18)
                    ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17)
                    ^ w[i - 2].rotate_right(19)
                    ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = h
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                h = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            self.state[0] = self.state[0].wrapping_add(a);
            self.state[1] = self.state[1].wrapping_add(b);
            self.state[2] = self.state[2].wrapping_add(c);
            self.state[3] = self.state[3].wrapping_add(d);
            self.state[4] = self.state[4].wrapping_add(e);
            self.state[5] = self.state[5].wrapping_add(f);
            self.state[6] = self.state[6].wrapping_add(g);
            self.state[7] = self.state[7].wrapping_add(h);
        }
        fn update(&mut self, mut data: &[u8]) {
            self.total = self.total.wrapping_add(data.len() as u64);
            if self.buf_len > 0 {
                let take = (64 - self.buf_len).min(data.len());
                self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
                self.buf_len += take;
                data = &data[take..];
                if self.buf_len == 64 {
                    let block = self.buf;
                    self.compress(&block);
                    self.buf_len = 0;
                }
            }
            while data.len() >= 64 {
                let mut block = [0u8; 64];
                block.copy_from_slice(&data[..64]);
                self.compress(&block);
                data = &data[64..];
            }
            if !data.is_empty() {
                self.buf[..data.len()].copy_from_slice(data);
                self.buf_len = data.len();
            }
        }
        fn finalize(mut self) -> [u8; 32] {
            let bit_len = self.total.wrapping_mul(8);
            let mut tail = [0u8; 128];
            tail[..self.buf_len].copy_from_slice(&self.buf[..self.buf_len]);
            tail[self.buf_len] = 0x80;
            let tail_len = if self.buf_len < 56 { 64 } else { 128 };
            tail[tail_len - 8..tail_len].copy_from_slice(&bit_len.to_be_bytes());
            for b in 0..(tail_len / 64) {
                let mut block = [0u8; 64];
                block.copy_from_slice(&tail[b * 64..(b + 1) * 64]);
                self.compress(&block);
            }
            let mut out = [0u8; 32];
            for i in 0..8 {
                out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_be_bytes());
            }
            out
        }
    }

    fn hex(bytes: &[u8]) -> String {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(DIGITS[(b >> 4) as usize] as char);
            out.push(DIGITS[(b & 0x0f) as usize] as char);
        }
        out
    }

    fn sha256_file(path: &Path) -> Result<(u64, String), String> {
        let mut f = File::open(path).map_err(|e| format!("open {}: {}", path.display(), e))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 128 * 1024];
        let mut total = 0u64;
        loop {
            let n = f.read(&mut buf).map_err(|e| format!("read: {}", e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            total += n as u64;
        }
        Ok((total, hex(&hasher.finalize())))
    }

    fn file_matches_manifest(path: &Path, f: &ManifestFile) -> bool {
        if !f.signature_ok {
            return false;
        }
        let Ok(meta) = fs::metadata(path) else {
            return false;
        };
        if !meta.is_file() {
            return false;
        }
        if f.size > 0 && meta.len() != f.size {
            return false;
        }
        if f.sha256.is_empty() {
            return true;
        }
        match sha256_file(path) {
            Ok((_, hash)) => hash.eq_ignore_ascii_case(&f.sha256),
            Err(_) => false,
        }
    }

    fn b64_encode(data: &[u8]) -> String {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
        let mut i = 0usize;
        while i + 3 <= data.len() {
            let n = ((data[i] as u32) << 16)
                | ((data[i + 1] as u32) << 8)
                | data[i + 2] as u32;
            out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
            out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
            out.push(ALPHABET[((n >> 6) & 63) as usize] as char);
            out.push(ALPHABET[(n & 63) as usize] as char);
            i += 3;
        }
        let rem = data.len() - i;
        if rem == 1 {
            let n = (data[i] as u32) << 16;
            out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
            out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        } else if rem == 2 {
            let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
            out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
            out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
            out.push(ALPHABET[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        out
    }

    fn le_u32(bytes: &[u8], off: usize) -> Option<u32> {
        let s = bytes.get(off..off + 4)?;
        Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn read_file_tail(path: &Path, len: u64) -> Result<Vec<u8>, String> {
        let mut f = File::open(path).map_err(|e| format!("open {}: {}", path.display(), e))?;
        let size = f
            .metadata()
            .map_err(|e| format!("stat {}: {}", path.display(), e))?
            .len();
        if len == 0 || len > size {
            return Err("footer length exceeds file size".into());
        }
        f.seek(SeekFrom::Start(size - len))
            .map_err(|e| format!("seek footer: {}", e))?;
        let mut buf = vec![0u8; len as usize];
        f.read_exact(&mut buf)
            .map_err(|e| format!("read footer: {}", e))?;
        Ok(buf)
    }

    fn digest_file_with_suffix(
        path: &Path,
        limit: Option<u64>,
        suffix: &[u8],
    ) -> Result<(u64, [u8; 32]), String> {
        let mut f = File::open(path).map_err(|e| format!("open {}: {}", path.display(), e))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 128 * 1024];
        let mut total = 0u64;
        loop {
            let want = match limit {
                Some(l) => {
                    if total >= l {
                        break;
                    }
                    (l - total).min(buf.len() as u64) as usize
                }
                None => buf.len(),
            };
            if want == 0 {
                break;
            }
            let n = f
                .read(&mut buf[..want])
                .map_err(|e| format!("read {}: {}", path.display(), e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            total += n as u64;
        }
        if let Some(l) = limit {
            if total != l {
                return Err("unexpected end of file".into());
            }
        }
        hasher.update(suffix);
        Ok((total, hasher.finalize()))
    }

    fn parse_metadata_object(bytes: &[u8]) -> Result<Vec<(String, Json)>, String> {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "metadata is not valid UTF-8".to_string())?;
        match parse_json(text)? {
            Json::Obj(obj) => Ok(obj),
            _ => Err("metadata root is not an object".into()),
        }
    }

    fn meta_require_str(obj: &[(String, Json)], key: &str) -> Result<String, String> {
        match jget(obj, key) {
            Some(Json::Str(s)) if !s.is_empty() => Ok(s.clone()),
            _ => Err(format!("metadata field '{}' is invalid", key)),
        }
    }

    fn meta_require_u64(obj: &[(String, Json)], key: &str) -> Result<u64, String> {
        match jget(obj, key) {
            Some(Json::Num(s)) => s
                .parse::<u64>()
                .map_err(|_| format!("metadata field '{}' is invalid", key)),
            _ => Err(format!("metadata field '{}' is invalid", key)),
        }
    }

    /// File-level signed footer metadata must contain exactly the standard
    /// fields for its footer kind and no legacy hash/signature/certificate
    /// fields. This mirrors scripts/verify-signed-files.ps1.
    fn assert_signed_metadata_fields(
        obj: &[(String, Json)],
        outer: bool,
    ) -> Result<(), String> {
        const FORBIDDEN: &[&str] = &[
            "certificate",
            "public_key",
            "thumbprint",
            "certificate_sha256",
            "sha256",
            "archive_sha256",
            "modified_at",
            "signature",
            "metadata_signature",
            "content_signature",
            "signature_algorithm",
            "metadata_version",
            "scheme",
        ];
        let allowed: &[&str] = if outer {
            &[
                "name",
                "destination_path",
                "path",
                "version",
                "product_version",
                "compression",
                "size",
                "critical",
            ]
        } else {
            &["name", "destination_path", "path", "version", "compression", "size"]
        };
        let kind = if outer { "outer" } else { "inner" };
        for (field, _) in obj {
            if FORBIDDEN.contains(&field.as_str()) {
                return Err(format!("metadata contains forbidden field '{}'", field));
            }
            if !allowed.contains(&field.as_str()) {
                return Err(format!(
                    "unexpected metadata field '{}' for {} footer",
                    field, kind
                ));
            }
        }
        for &field in allowed {
            // `critical` is optional for backwards compatibility with legacy
            // 7-field outer footers; all other allowed fields are required.
            if outer && field == "critical" {
                continue;
            }
            if jget(obj, field).is_none() {
                return Err(format!("metadata is missing required field '{}'", field));
            }
        }
        if outer {
            if let Some(v) = jget(obj, "critical") {
                if !matches!(v, Json::Bool(_)) {
                    return Err("outer metadata field 'critical' must be a boolean".into());
                }
            }
        }
        let meta_path = meta_require_str(obj, "path")?.replace('\\', "/");
        let normalized = meta_path.trim_start_matches('/');
        let base_name = normalized.rsplit('/').next().unwrap_or(normalized);
        let meta_name = meta_require_str(obj, "name")?;
        if meta_name != base_name {
            return Err(format!(
                "metadata name '{}' does not match path basename '{}'",
                meta_name, base_name
            ));
        }
        Ok(())
    }

    /// Verify the signed outer footer on a downloaded container before any
    /// extraction. Returns the 7z core length (file size without footer).
    fn verify_outer_container(path: &Path, mf: &ManifestFile) -> Result<u64, String> {
        if !mf.signature_ok {
            return Err("manifest signature is not valid".into());
        }
        let size = fs::metadata(path)
            .map_err(|e| format!("stat container: {}", e))?
            .len();
        if size < 6 + 20 {
            return Err("file is too small to contain a signed outer footer".into());
        }
        {
            let mut f = File::open(path).map_err(|e| format!("open container: {}", e))?;
            let mut sig = [0u8; 6];
            f.read_exact(&mut sig)
                .map_err(|e| format!("read 7z signature: {}", e))?;
            if &sig != b"7z\xbc\xaf\x27\x1c" {
                return Err("file is not a 7z container".into());
            }
        }
        let trailer = read_file_tail(path, 20)?;
        if &trailer[12..20] != OUTER_MAGIC {
            return Err("signed outer footer magic is missing".into());
        }
        let meta_len = le_u32(&trailer, 0).ok_or_else(|| "invalid footer trailer".to_string())? as usize;
        let meta_sig_len =
            le_u32(&trailer, 4).ok_or_else(|| "invalid footer trailer".to_string())? as usize;
        let content_sig_len =
            le_u32(&trailer, 8).ok_or_else(|| "invalid footer trailer".to_string())? as usize;
        if meta_len < 2 || meta_len > MAX_FOOTER_METADATA_SIZE {
            return Err("invalid outer metadata length".into());
        }
        if meta_sig_len != RSA_SIGNATURE_SIZE || content_sig_len != RSA_SIGNATURE_SIZE {
            return Err("invalid outer signature length".into());
        }
        let footer_len = meta_len
            .checked_add(meta_sig_len)
            .and_then(|v| v.checked_add(content_sig_len))
            .and_then(|v| v.checked_add(20))
            .ok_or_else(|| "outer footer length overflow".to_string())?;
        if footer_len as u64 > size {
            return Err("outer footer length exceeds file size".into());
        }
        let core_len = size - footer_len as u64;
        if core_len < 6 {
            return Err("7z archive core is empty".into());
        }
        let footer = read_file_tail(path, footer_len as u64)?;
        let meta_bytes = &footer[..meta_len];
        let meta_sig = &footer[meta_len..meta_len + meta_sig_len];
        let content_sig =
            &footer[meta_len + meta_sig_len..meta_len + meta_sig_len + content_sig_len];
        let obj = parse_metadata_object(meta_bytes)?;
        if meta_require_u64(&obj, "metadata_version")? != 1 {
            return Err("unsupported outer metadata_version".into());
        }
        if meta_require_str(&obj, "scheme")?.as_str() != OUTER_SCHEME {
            return Err("outer metadata scheme mismatch".into());
        }
        if meta_require_str(&obj, "signature_algorithm")?.as_str() != SIGNATURE_ALGORITHM {
            return Err("outer metadata signature algorithm mismatch".into());
        }
        if meta_require_str(&obj, "compression")?.as_str() != "7z" {
            return Err("outer metadata compression mismatch".into());
        }
        let meta_path = meta_require_str(&obj, "path")?.replace('\\', "/");
        let meta_path = meta_path.trim_start_matches('/').to_string();
        if meta_path != mf.path {
            return Err(format!(
                "outer metadata path '{}' does not match '{}'",
                meta_path, mf.path
            ));
        }
        let dest = meta_require_str(&obj, "destination_path")?;
        if dest != mf.destination_path {
            return Err("outer metadata destination_path mismatch".into());
        }
        let version = meta_require_str(&obj, "version")?;
        if version != mf.version {
            return Err(format!(
                "outer metadata version '{}' does not match manifest '{}'",
                version, mf.version
            ));
        }
        let product_version = meta_require_str(&obj, "product_version")?;
        if product_version != mf.product_version {
            return Err("outer metadata product_version mismatch".into());
        }
        let size_field = meta_require_u64(&obj, "size")?;
        if size_field != mf.size {
            return Err("outer metadata size mismatch".into());
        }
        let canonical = outer_canonical(
            &dest,
            &meta_path,
            &version,
            &product_version,
            "7z",
            size_field,
            None,
        );
        let canonical_bytes = canonical.as_bytes();
        let mut hasher = Sha256::new();
        hasher.update(canonical_bytes);
        let meta_digest = hasher.finalize();
        if !codesign::verify_rsa_sha256_digest(&meta_digest, meta_sig) {
            return Err("outer metadata signature verification failed".into());
        }
        if meta_sig != mf.metadata_signature.as_slice() {
            return Err("outer metadata signature does not match manifest".into());
        }
        if content_sig != mf.content_signature.as_slice() {
            return Err("outer content signature does not match manifest".into());
        }
        let (_, content_digest) =
            digest_file_with_suffix(path, Some(core_len), canonical_bytes)?;
        if !codesign::verify_rsa_sha256_digest(&content_digest, content_sig) {
            return Err("outer content signature verification failed".into());
        }
        Ok(core_len)
    }

    /// Verify the extracted inner-signed payload, then strip the inner footer
    /// so the installed file is the exact original payload bytes. Returns the
    /// base64 inner signature saved in the local metadata cache.
    fn verify_and_strip_inner(path: &Path, mf: &ManifestFile) -> Result<String, String> {
        let size = fs::metadata(path)
            .map_err(|e| format!("stat extracted file: {}", e))?
            .len();
        if size < 16 {
            return Err("extracted file is too small for inner footer".into());
        }
        let trailer = read_file_tail(path, 16)?;
        if &trailer[8..16] != INNER_MAGIC {
            return Err("signed inner footer magic is missing".into());
        }
        let meta_len = le_u32(&trailer, 0).ok_or_else(|| "invalid inner trailer".to_string())? as usize;
        let sig_len = le_u32(&trailer, 4).ok_or_else(|| "invalid inner trailer".to_string())? as usize;
        if meta_len < 2 || meta_len > MAX_FOOTER_METADATA_SIZE {
            return Err("invalid inner metadata length".into());
        }
        if sig_len != RSA_SIGNATURE_SIZE {
            return Err("invalid inner signature length".into());
        }
        let footer_len = meta_len
            .checked_add(sig_len)
            .and_then(|v| v.checked_add(16))
            .ok_or_else(|| "inner footer length overflow".to_string())?;
        if footer_len as u64 > size {
            return Err("inner footer length exceeds file size".into());
        }
        let payload_len = size - footer_len as u64;
        let footer = read_file_tail(path, footer_len as u64)?;
        let meta_bytes = &footer[..meta_len];
        let sig = &footer[meta_len..meta_len + sig_len];
        let obj = parse_metadata_object(meta_bytes)?;
        if meta_require_u64(&obj, "metadata_version")? != 1 {
            return Err("unsupported inner metadata_version".into());
        }
        if meta_require_str(&obj, "scheme")?.as_str() != INNER_SCHEME {
            return Err("inner metadata scheme mismatch".into());
        }
        if meta_require_str(&obj, "signature_algorithm")?.as_str() != SIGNATURE_ALGORITHM {
            return Err("inner metadata signature algorithm mismatch".into());
        }
        if meta_require_str(&obj, "compression")?.as_str() != "none" {
            return Err("inner metadata compression mismatch".into());
        }
        let dest = meta_require_str(&obj, "destination_path")?;
        if dest != mf.destination_path {
            return Err("inner metadata destination_path mismatch".into());
        }
        let meta_path = meta_require_str(&obj, "path")?.replace('\\', "/");
        let meta_path = meta_path.trim_start_matches('/').to_string();
        if meta_path != mf.path {
            return Err(format!(
                "inner metadata path '{}' does not match '{}'",
                meta_path, mf.path
            ));
        }
        let version = meta_require_str(&obj, "version")?;
        if version != mf.version {
            return Err(format!(
                "inner metadata version '{}' does not match manifest '{}'",
                version, mf.version
            ));
        }
        if meta_require_u64(&obj, "size")? != payload_len {
            return Err("inner metadata size mismatch".into());
        }
        if payload_len != mf.size {
            return Err(format!(
                "extracted payload size mismatch ({} / {})",
                payload_len, mf.size
            ));
        }
        let canonical = inner_canonical(&dest, &meta_path, &version, payload_len);
        let canonical_bytes = canonical.as_bytes();
        let (_, digest) = digest_file_with_suffix(path, Some(payload_len), canonical_bytes)?;
        if !codesign::verify_rsa_sha256_digest(&digest, sig) {
            return Err("inner signature verification failed".into());
        }
        {
            let f = OpenOptions::new()
                .write(true)
                .open(path)
                .map_err(|e| format!("open extracted file for stripping footer: {}", e))?;
            f.set_len(payload_len)
                .map_err(|e| format!("strip inner footer: {}", e))?;
        }
        Ok(b64_encode(sig))
    }

    /// Verify a new-format outer container footer. The trailer carries outer
    /// metadata JSON and a single file-level RSA-SHA256 signature over the 7z
    /// core bytes + canonical metadata fields. Returns the 7z core length.
    fn verify_outer_file_container(path: &Path, mf: &ManifestFile) -> Result<u64, String> {
        if !mf.file_signed {
            return Err("manifest entry is not file-signed".into());
        }
        let size = fs::metadata(path)
            .map_err(|e| format!("stat container: {}", e))?
            .len();
        if size < 6 + 16 {
            return Err("file is too small to contain a signed outer footer".into());
        }
        if size != mf.archive_size {
            return Err(format!(
                "container size {} does not match manifest archive_size {}",
                size, mf.archive_size
            ));
        }
        {
            let mut f = File::open(path).map_err(|e| format!("open container: {}", e))?;
            let mut sig = [0u8; 6];
            f.read_exact(&mut sig)
                .map_err(|e| format!("read 7z signature: {}", e))?;
            if &sig != b"7z\xbc\xaf\x27\x1c" {
                return Err("file is not a 7z container".into());
            }
        }
        let trailer = read_file_tail(path, 16)?;
        if &trailer[8..16] != FILE_OUTER_MAGIC {
            return Err("signed outer file footer magic is missing".into());
        }
        let meta_len =
            le_u32(&trailer, 0).ok_or_else(|| "invalid footer trailer".to_string())? as usize;
        let sig_len =
            le_u32(&trailer, 4).ok_or_else(|| "invalid footer trailer".to_string())? as usize;
        if meta_len < 2 || meta_len > MAX_FOOTER_METADATA_SIZE {
            return Err("invalid outer metadata length".into());
        }
        if sig_len != RSA_SIGNATURE_SIZE {
            return Err("invalid outer file signature length".into());
        }
        let footer_len = meta_len
            .checked_add(sig_len)
            .and_then(|v| v.checked_add(16))
            .ok_or_else(|| "outer footer length overflow".to_string())?;
        if footer_len as u64 > size {
            return Err("outer footer length exceeds file size".into());
        }
        let core_len = size - footer_len as u64;
        if core_len < 6 {
            return Err("7z archive core is empty".into());
        }
        let footer = read_file_tail(path, footer_len as u64)?;
        let meta_bytes = &footer[..meta_len];
        let sig = &footer[meta_len..meta_len + sig_len];
        let obj = parse_metadata_object(meta_bytes)?;
        assert_signed_metadata_fields(&obj, true)?;
        let meta_name = meta_require_str(&obj, "name")?;
        if meta_name != mf.name {
            return Err(format!(
                "outer metadata name '{}' does not match '{}'",
                meta_name, mf.name
            ));
        }
        if meta_require_str(&obj, "compression")?.as_str() != "7z" {
            return Err("outer metadata compression mismatch".into());
        }
        let meta_path = meta_require_str(&obj, "path")?.replace('\\', "/");
        let meta_path = meta_path.trim_start_matches('/').to_string();
        if meta_path != mf.path {
            return Err(format!(
                "outer metadata path '{}' does not match '{}'",
                meta_path, mf.path
            ));
        }
        let dest = meta_require_str(&obj, "destination_path")?;
        if dest != mf.destination_path {
            return Err("outer metadata destination_path mismatch".into());
        }
        let version = meta_require_str(&obj, "version")?;
        if version != mf.version {
            return Err(format!(
                "outer metadata version '{}' does not match manifest '{}'",
                version, mf.version
            ));
        }
        let product_version = meta_require_str(&obj, "product_version")?;
        if product_version != mf.product_version {
            return Err("outer metadata product_version mismatch".into());
        }
        let size_field = meta_require_u64(&obj, "size")?;
        if size_field != mf.size {
            return Err("outer metadata size mismatch".into());
        }
        let footer_critical = match jget(&obj, "critical") {
            Some(Json::Bool(b)) => *b,
            Some(_) => {
                return Err("outer metadata field 'critical' must be a boolean".into());
            }
            None => false,
        };
        if footer_critical != mf.critical {
            return Err(format!(
                "outer metadata critical flag {} does not match manifest {}",
                footer_critical, mf.critical
            ));
        }
        let canonical_critical = if jget(&obj, "critical").is_some() {
            Some(footer_critical)
        } else {
            None
        };
        let canonical = outer_canonical(
            &dest,
            &meta_path,
            &version,
            &product_version,
            "7z",
            size_field,
            canonical_critical,
        );
        let (_, digest) =
            digest_file_with_suffix(path, Some(core_len), canonical.as_bytes())?;
        if !codesign::verify_rsa_sha256_digest(&digest, sig) {
            return Err("outer file signature verification failed".into());
        }
        Ok(core_len)
    }

    /// Verify a new-format inner signed payload file using the embedded
    /// certificate and the metadata embedded in the file's own footer. The
    /// footer is kept in place so the installed file can be re-verified
    /// locally on every check without any online manifest or cache lookup.
    fn verify_inner_file(path: &Path, mf: &ManifestFile) -> Result<String, String> {
        let size = fs::metadata(path)
            .map_err(|e| format!("stat extracted file: {}", e))?
            .len();
        if size < 16 {
            return Err("extracted file is too small for inner footer".into());
        }
        let trailer = read_file_tail(path, 16)?;
        if &trailer[8..16] != FILE_INNER_MAGIC {
            return Err("signed inner file footer magic is missing".into());
        }
        let meta_len =
            le_u32(&trailer, 0).ok_or_else(|| "invalid inner trailer".to_string())? as usize;
        let sig_len =
            le_u32(&trailer, 4).ok_or_else(|| "invalid inner trailer".to_string())? as usize;
        if meta_len < 2 || meta_len > MAX_FOOTER_METADATA_SIZE {
            return Err("invalid inner metadata length".into());
        }
        if sig_len != RSA_SIGNATURE_SIZE {
            return Err("invalid inner file signature length".into());
        }
        let footer_len = meta_len
            .checked_add(sig_len)
            .and_then(|v| v.checked_add(16))
            .ok_or_else(|| "inner footer length overflow".to_string())?;
        if footer_len as u64 > size {
            return Err("inner footer length exceeds file size".into());
        }
        let payload_len = size - footer_len as u64;
        let footer = read_file_tail(path, footer_len as u64)?;
        let meta_bytes = &footer[..meta_len];
        let sig = &footer[meta_len..meta_len + sig_len];
        let obj = parse_metadata_object(meta_bytes)?;
        assert_signed_metadata_fields(&obj, false)?;
        let meta_name = meta_require_str(&obj, "name")?;
        if meta_name != mf.name {
            return Err(format!(
                "inner metadata name '{}' does not match '{}'",
                meta_name, mf.name
            ));
        }
        if meta_require_str(&obj, "compression")?.as_str() != "none" {
            return Err("inner metadata compression mismatch".into());
        }
        let dest = meta_require_str(&obj, "destination_path")?;
        if dest != mf.destination_path {
            return Err("inner metadata destination_path mismatch".into());
        }
        let meta_path = meta_require_str(&obj, "path")?.replace('\\', "/");
        let meta_path = meta_path.trim_start_matches('/').to_string();
        if meta_path != mf.path {
            return Err(format!(
                "inner metadata path '{}' does not match '{}'",
                meta_path, mf.path
            ));
        }
        let version = meta_require_str(&obj, "version")?;
        if version != mf.version {
            return Err(format!(
                "inner metadata version '{}' does not match manifest '{}'",
                version, mf.version
            ));
        }
        if meta_require_u64(&obj, "size")? != payload_len {
            return Err("inner metadata size mismatch".into());
        }
        if payload_len != mf.size {
            return Err(format!(
                "extracted payload size mismatch ({} / {})",
                payload_len, mf.size
            ));
        }
        let canonical = inner_canonical(&dest, &meta_path, &version, payload_len);
        let (_, digest) =
            digest_file_with_suffix(path, Some(payload_len), canonical.as_bytes())?;
        if !codesign::verify_rsa_sha256_digest(&digest, sig) {
            return Err("inner file signature verification failed".into());
        }
        Ok(b64_encode(sig))
    }

    /// Read the version embedded in an installed file's own signed footer
    /// metadata (WSANXTF1 inner or WSANXTF2 outer), even when verification
    /// against the current manifest fails because the versions differ.
    fn read_embedded_footer_version(path: &Path, mf: &ManifestFile) -> Option<String> {
        let meta = fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() < 16 {
            return None;
        }
        let trailer = read_file_tail(path, 16).ok()?;
        let magic = &trailer[8..16];
        let outer = if magic == FILE_OUTER_MAGIC {
            true
        } else if magic == FILE_INNER_MAGIC {
            false
        } else {
            return None;
        };
        let meta_len = le_u32(&trailer, 0)? as usize;
        let sig_len = le_u32(&trailer, 4)? as usize;
        if meta_len < 2 || meta_len > MAX_FOOTER_METADATA_SIZE || sig_len != RSA_SIGNATURE_SIZE {
            return None;
        }
        let footer_len = (meta_len as u64)
            .checked_add(sig_len as u64)?
            .checked_add(16)?;
        if footer_len > meta.len() {
            return None;
        }
        let footer = read_file_tail(path, footer_len).ok()?;
        let obj = parse_metadata_object(&footer[..meta_len]).ok()?;
        assert_signed_metadata_fields(&obj, outer).ok()?;
        let compression = meta_require_str(&obj, "compression").ok()?;
        let expected_compression = if outer { "7z" } else { "none" };
        if compression != expected_compression {
            return None;
        }
        let dest = meta_require_str(&obj, "destination_path").ok()?;
        if dest != mf.destination_path {
            return None;
        }
        let meta_path = meta_require_str(&obj, "path").ok()?.replace('\\', "/");
        if meta_path.trim_start_matches('/') != mf.path {
            return None;
        }
        let version = meta_require_str(&obj, "version").ok()?;
        if version.trim().is_empty() {
            return None;
        }
        Some(version)
    }

    /// SHA-256 of the payload bytes of an installed inner-signed file (the
    /// bytes before the WSANXTF1 footer). Used only for hash-based update
    /// detection against the manifest's top-level `payload_hashes`.
    fn payload_sha256_inner(path: &Path) -> Option<String> {
        let meta = fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() < 16 {
            return None;
        }
        let trailer = read_file_tail(path, 16).ok()?;
        if &trailer[8..16] != FILE_INNER_MAGIC {
            return None;
        }
        let meta_len = le_u32(&trailer, 0)? as u64;
        let sig_len = le_u32(&trailer, 4)? as u64;
        if meta_len < 2
            || meta_len > MAX_FOOTER_METADATA_SIZE as u64
            || sig_len != RSA_SIGNATURE_SIZE as u64
        {
            return None;
        }
        let footer_len = meta_len.checked_add(sig_len)?.checked_add(16)?;
        if footer_len > meta.len() {
            return None;
        }
        let payload_len = meta.len() - footer_len;
        let (_, digest) = digest_file_with_suffix(path, Some(payload_len), &[]).ok()?;
        Some(hex(&digest))
    }

    fn expected_payload_hash<'a>(
        payload_hashes: &'a HashMap<String, String>,
        f: &ManifestFile,
    ) -> Option<&'a str> {
        let key = f.path.replace('\\', "/");
        let key = key.trim_start_matches('/');
        payload_hashes
            .get(key)
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }

    /// Compare dot-separated version numbers numerically (e.g. 1.2 < 1.10).
    fn compare_version_strings(a: &str, b: &str) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        fn numeric_parts(v: &str) -> Vec<u64> {
            v.trim()
                .trim_start_matches(|c| c == 'v' || c == 'V')
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse::<u64>().unwrap_or(0))
                .collect()
        }
        let pa = numeric_parts(a);
        let pb = numeric_parts(b);
        if pa.is_empty() && pb.is_empty() {
            return a.trim().cmp(b.trim());
        }
        let n = pa.len().max(pb.len());
        for i in 0..n {
            let x = pa.get(i).copied().unwrap_or(0);
            let y = pb.get(i).copied().unwrap_or(0);
            match x.cmp(&y) {
                Ordering::Equal => {}
                ord => return ord,
            }
        }
        Ordering::Equal
    }

    fn restore_backup(backup: &Path, target: &Path) {
        if backup.exists() {
            let _ = kill_processes_using(target);
            let _ = fs::remove_file(target);
            if fs::rename(backup, target).is_err() {
                if fs::copy(backup, target).is_ok() {
                    let _ = fs::remove_file(backup);
                }
            }
            forget_backup(backup);
        } else if target.exists() {
            let _ = kill_processes_using(target);
            let _ = fs::remove_file(target);
        }
    }

    #[derive(Clone, Default)]
    #[allow(dead_code)]
    struct FileMeta {
        modified_at: u64,
        sha256: String,
        version: String,
        inner_signature: String,
    }

    fn meta_store() -> &'static Mutex<HashMap<String, FileMeta>> {
        static META: OnceLock<Mutex<HashMap<String, FileMeta>>> = OnceLock::new();
        // Verification state lives in memory only for this process. It is
        // never loaded from or written to installed_meta.tsv or any other
        // local cache file.
        META.get_or_init(|| Mutex::new(HashMap::new()))
    }

    fn meta_put(path: &str, modified_at: u64, sha: &str) {
        let met = FileMeta {
            modified_at,
            sha256: sha.to_string(),
            version: String::new(),
            inner_signature: String::new(),
        };
        meta_put_many(vec![(path.to_string(), met)]);
    }

    fn meta_put_v3(path: &str, version: &str, inner_signature: &str) {
        let met = FileMeta {
            modified_at: 0,
            sha256: String::new(),
            version: version.to_string(),
            inner_signature: inner_signature.to_string(),
        };
        meta_put_many(vec![(path.to_string(), met)]);
    }

    fn meta_put_many(items: Vec<(String, FileMeta)>) {
        if items.is_empty() {
            return;
        }
        if let Ok(mut g) = meta_store().lock() {
            for (path, met) in items {
                g.insert(path, met);
            }
        }
    }

    /// Validate and adopt an installed file that is still in signed upload
    /// form: either the compressed outer container (`7z` + `WSANXTF2` footer)
    /// or the extracted inner-signed payload (`...` + `WSANXTF1` footer).
    /// Verification only uses the footer metadata and the embedded certificate
    /// from the file itself. Inner signed files keep their footer so checks can
    /// always re-verify the installed file locally.
    fn adopt_installed_signed_file(local_path: &Path, mf: &ManifestFile) -> bool {
        if !mf.file_signed || !mf.signature_ok {
            return false;
        }
        let Ok(meta) = fs::metadata(local_path) else {
            return false;
        };
        if !meta.is_file() || meta.len() < 16 {
            return false;
        }
        let Ok(trailer) = read_file_tail(local_path, 16) else {
            return false;
        };
        let is_outer = &trailer[8..16] == FILE_OUTER_MAGIC;
        let is_inner = &trailer[8..16] == FILE_INNER_MAGIC;
        if !is_outer && !is_inner {
            return false;
        }
        let Some(parent) = local_path.parent() else {
            return false;
        };
        let Some(file_name) = local_path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        if is_outer {
            if meta.len() != mf.archive_size {
                return false;
            }
            let core_len = match verify_outer_file_container(local_path, mf) {
                Ok(len) => len,
                Err(_) => return false,
            };
            let Some(seven) = find_7z_exe() else {
                return false;
            };
            let working = combined_container_path(parent, file_name);
            let backup = backup_path(parent, file_name);
            let _ = fs::remove_file(&working);
            if fs::copy(local_path, &working).is_err() {
                let _ = fs::remove_file(&working);
                return false;
            }
            let truncated = OpenOptions::new()
                .write(true)
                .open(&working)
                .and_then(|f| f.set_len(core_len))
                .is_ok();
            if !truncated {
                let _ = fs::remove_file(&working);
                return false;
            }
            let _ = kill_processes_using(local_path);
            if backup.exists() {
                let _ = kill_processes_using(&backup);
                let _ = fs::remove_file(&backup);
            }
            let mut moved_old = false;
            for attempt in 0..4 {
                if attempt > 0 {
                    let _ = kill_processes_using(local_path);
                    thread::sleep(Duration::from_millis(160));
                }
                if fs::rename(local_path, &backup).is_ok() {
                    mark_backup_created(&backup);
                    moved_old = true;
                    break;
                }
            }
            if !moved_old {
                let _ = fs::remove_file(&working);
                return false;
            }
            let extracted = extract_into_destination(
                Some(seven.as_path()),
                &working,
                local_path,
                &mf.name,
            )
            .is_ok();
            let _ = fs::remove_file(&working);
            if !extracted {
                let _ = fs::remove_file(local_path);
                restore_backup(&backup, local_path);
                return false;
            }
            match verify_inner_file(local_path, mf) {
                Ok(inner_signature) => {
                    cleanup_part_files(parent, file_name);
                    cleanup_temp_archives(parent, file_name);
                    meta_put_v3(&mf.path, &mf.version, &inner_signature);
                    true
                }
                Err(_) => {
                    let _ = fs::remove_file(local_path);
                    restore_backup(&backup, local_path);
                    false
                }
            }
        } else {
            match verify_inner_file(local_path, mf) {
                Ok(inner_signature) => {
                    cleanup_part_files(parent, file_name);
                    cleanup_temp_archives(parent, file_name);
                    meta_put_v3(&mf.path, &mf.version, &inner_signature);
                    true
                }
                Err(_) => false,
            }
        }
    }

    /// Verification is local only: a file is Verified only when it carries a
    /// valid WSANXTF1/WSANXTF2 footer checked against the embedded certificate.
    /// When verification fails against the current manifest but the file still
    /// embeds footer metadata whose version differs from the manifest version,
    /// classify it as Update (local older) or Downgrade (local newer) instead
    /// of Repair/Invalid. Plain/unsigned files remain Invalid.
    fn classify_file(
        local_path: &Path,
        f: &ManifestFile,
        payload_hashes: &HashMap<String, String>,
    ) -> EntryStatus {
        if !f.signature_ok {
            return EntryStatus::Invalid;
        }
        if !local_path.exists() {
            return EntryStatus::Missing;
        }
        let expected_hash = expected_payload_hash(payload_hashes, f);
        if f.file_signed && !f.v3_container {
            if adopt_installed_signed_file(local_path, f) {
                // Hash-based change detection: the installed file is signed
                // and its footer version matches, but the payload bytes differ
                // from the current build => same-version fix update.
                if let Some(expected) = expected_hash {
                    if let Some(actual) = payload_sha256_inner(local_path) {
                        if !actual.eq_ignore_ascii_case(expected) {
                            return match read_embedded_footer_version(local_path, f) {
                                Some(local_version) => {
                                    match compare_version_strings(&local_version, &f.version) {
                                        std::cmp::Ordering::Less => EntryStatus::Update,
                                        std::cmp::Ordering::Greater => EntryStatus::Downgrade,
                                        std::cmp::Ordering::Equal => EntryStatus::Update,
                                    }
                                }
                                None => EntryStatus::Update,
                            };
                        }
                    }
                }
                return EntryStatus::Verified;
            }
            if let Some(local_version) = read_embedded_footer_version(local_path, f) {
                match compare_version_strings(&local_version, &f.version) {
                    std::cmp::Ordering::Less => return EntryStatus::Update,
                    std::cmp::Ordering::Greater => return EntryStatus::Downgrade,
                    std::cmp::Ordering::Equal => {
                        if let Some(expected) = expected_hash {
                            if let Some(actual) = payload_sha256_inner(local_path) {
                                if !actual.eq_ignore_ascii_case(expected) {
                                    return EntryStatus::Update;
                                }
                            }
                        }
                        return EntryStatus::Invalid;
                    }
                }
            }
            return EntryStatus::Invalid;
        }
        EntryStatus::Invalid
    }

    // -----------------------------------------------------------------------
    // WinHTTP (raw FFI; no crates).
    // -----------------------------------------------------------------------
    mod http {
        use super::*;
        use std::ptr;

        const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
        // WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER
        const WINHTTP_QUERY_STATUS_CODE_NUMBER: u32 = 19 | 0x2000_0000;

        #[cfg(target_os = "windows")]
#[link(name = "winhttp")]
        extern "system" {
            fn WinHttpOpen(
                agent: *const u16,
                access_type: u32,
                proxy: *const u16,
                bypass: *const u16,
                flags: u32,
            ) -> *mut c_void;
            fn WinHttpConnect(
                session: *mut c_void,
                host: *const u16,
                port: u16,
                reserved: u32,
            ) -> *mut c_void;
            fn WinHttpOpenRequest(
                connect: *mut c_void,
                verb: *const u16,
                object: *const u16,
                version: *const u16,
                referrer: *const u16,
                accept_types: *const *const u16,
                flags: u32,
            ) -> *mut c_void;
            fn WinHttpSendRequest(
                request: *mut c_void,
                headers: *const u16,
                headers_len: u32,
                optional: *mut c_void,
                optional_len: u32,
                total_len: u32,
                context: usize,
            ) -> i32;
            fn WinHttpReceiveResponse(request: *mut c_void, reserved: *mut c_void) -> i32;
            fn WinHttpQueryHeaders(
                request: *mut c_void,
                info_level: u32,
                name: *const u16,
                buffer: *mut c_void,
                buffer_len: *mut u32,
                index: *mut u32,
            ) -> i32;
            fn WinHttpQueryDataAvailable(request: *mut c_void, bytes: *mut u32) -> i32;
            fn WinHttpReadData(
                request: *mut c_void,
                buffer: *mut c_void,
                bytes_to_read: u32,
                bytes_read: *mut u32,
            ) -> i32;
            fn WinHttpSetTimeouts(
                session: *mut c_void,
                resolve: i32,
                connect: i32,
                send: i32,
                receive: i32,
            ) -> i32;
            fn WinHttpCloseHandle(handle: *mut c_void) -> i32;
        }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
        #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
        extern "system" {
            fn GetLastError() -> u32;
        }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
        fn wide(s: &str) -> Vec<u16> {
            s.encode_utf16().chain(std::iter::once(0)).collect()
        }

        struct Handle(*mut c_void);
        impl Drop for Handle {
            fn drop(&mut self) {
                if !self.0.is_null() {
                    unsafe {
                        WinHttpCloseHandle(self.0);
                    }
                }
            }
        }

        fn parse_url(url: &str) -> Result<(String, u16, String, bool), String> {
            let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
                (true, r)
            } else if let Some(r) = url.strip_prefix("http://") {
                (false, r)
            } else {
                return Err("unsupported URL scheme".into());
            };
            let (authority, path) = match rest.find('/') {
                Some(i) => (&rest[..i], &rest[i..]),
                None => (rest, "/"),
            };
            let authority = authority.rsplit('@').next().unwrap_or(authority);
            if authority.is_empty() {
                return Err("URL host is empty".into());
            }
            if authority.starts_with('[') {
                return Err("IPv6 URL host unsupported".into());
            }
            let (host, port) = if let Some(i) = authority.rfind(':') {
                let p = authority[i + 1..]
                    .parse::<u16>()
                    .map_err(|_| "bad URL port".to_string())?;
                (authority[..i].to_string(), p)
            } else {
                (authority.to_string(), if secure { 443 } else { 80 })
            };
            if host.is_empty() {
                return Err("URL host is empty".into());
            }
            Ok((host, port, path.to_string(), secure))
        }

        pub fn get_stream<F>(
            url: &str,
            cancel: &AtomicBool,
            max_bytes: Option<u64>,
            mut on_chunk: F,
        ) -> Result<u64, String>
        where
            F: FnMut(&[u8]) -> Result<(), String>,
        {
            get_stream_inner(url, None, cancel, max_bytes, &mut on_chunk)
        }

        /// GET with a `Range: bytes=start-end` header, used to fetch one
        /// parallel chunk of a remote archive.
        pub fn get_stream_range<F>(
            url: &str,
            start: u64,
            end: u64,
            cancel: &AtomicBool,
            max_bytes: Option<u64>,
            mut on_chunk: F,
        ) -> Result<u64, String>
        where
            F: FnMut(&[u8]) -> Result<(), String>,
        {
            get_stream_inner(url, Some((start, end)), cancel, max_bytes, &mut on_chunk)
        }

        fn get_stream_inner<F>(
            url: &str,
            range: Option<(u64, u64)>,
            cancel: &AtomicBool,
            max_bytes: Option<u64>,
            on_chunk: &mut F,
        ) -> Result<u64, String>
        where
            F: FnMut(&[u8]) -> Result<(), String>,
        {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let (host, port, path, secure) = parse_url(url)?;
            let agent = wide("DSA-Next/1.2");
            let session = Handle(unsafe {
                WinHttpOpen(agent.as_ptr(), 0, ptr::null(), ptr::null(), 0)
            });
            if session.0.is_null() {
                return Err(format!("WinHttpOpen failed ({})", unsafe { GetLastError() }));
            }
            unsafe {
                WinHttpSetTimeouts(session.0, 8000, 8000, 15000, 30000);
            }
            let host_w = wide(&host);
            let connect = Handle(unsafe { WinHttpConnect(session.0, host_w.as_ptr(), port, 0) });
            if connect.0.is_null() {
                return Err(format!("WinHttpConnect failed ({})", unsafe {
                    GetLastError()
                }));
            }
            let verb = wide("GET");
            let path_w = wide(&path);
            let request = Handle(unsafe {
                WinHttpOpenRequest(
                    connect.0,
                    verb.as_ptr(),
                    path_w.as_ptr(),
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    if secure { WINHTTP_FLAG_SECURE } else { 0 },
                )
            });
            if request.0.is_null() {
                return Err(format!("WinHttpOpenRequest failed ({})", unsafe {
                    GetLastError()
                }));
            }
            let mut header_text = String::from(
                "User-Agent: DSA-Next/1.2\r\nAccept: application/octet-stream, application/json, */*\r\n",
            );
            if let Some((start, end)) = range {
                header_text.push_str(&format!("Range: bytes={}-{}\r\n", start, end));
            }
            let headers = wide(&header_text);
            let sent = unsafe {
                WinHttpSendRequest(
                    request.0,
                    headers.as_ptr(),
                    (headers.len().saturating_sub(1)) as u32,
                    ptr::null_mut(),
                    0,
                    0,
                    0,
                )
            };
            if sent == 0 {
                return Err(format!("WinHttpSendRequest failed ({})", unsafe {
                    GetLastError()
                }));
            }
            if unsafe { WinHttpReceiveResponse(request.0, ptr::null_mut()) } == 0 {
                return Err(format!("WinHttpReceiveResponse failed ({})", unsafe {
                    GetLastError()
                }));
            }
            let mut status = 0u32;
            let mut status_len = std::mem::size_of::<u32>() as u32;
            let qok = unsafe {
                WinHttpQueryHeaders(
                    request.0,
                    WINHTTP_QUERY_STATUS_CODE_NUMBER,
                    ptr::null(),
                    &mut status as *mut u32 as *mut c_void,
                    &mut status_len,
                    ptr::null_mut(),
                )
            };
            if qok == 0 {
                return Err(format!("WinHttpQueryHeaders failed ({})", unsafe {
                    GetLastError()
                }));
            }
            if !(200..300).contains(&status) {
                return Err(format!("HTTP {}", status));
            }
            if range.is_some() && status != 206 {
                return Err(format!("HTTP {} (range unsupported)", status));
            }
            let mut total = 0u64;
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                let mut avail = 0u32;
                if unsafe { WinHttpQueryDataAvailable(request.0, &mut avail) } == 0 {
                    return Err(format!("WinHttpQueryDataAvailable failed ({})", unsafe {
                        GetLastError()
                    }));
                }
                if avail == 0 {
                    break;
                }
                let want = avail.min(buf.len() as u32);
                let mut got = 0u32;
                if unsafe {
                    WinHttpReadData(
                        request.0,
                        buf.as_mut_ptr() as *mut c_void,
                        want,
                        &mut got,
                    )
                } == 0
                {
                    return Err(format!("WinHttpReadData failed ({})", unsafe {
                        GetLastError()
                    }));
                }
                if got == 0 {
                    break;
                }
                total += got as u64;
                if let Some(max) = max_bytes {
                    if total > max {
                        return Err("response is unexpectedly large".into());
                    }
                }
                on_chunk(&buf[..got as usize])?;
            }
            Ok(total)
        }

        pub fn fetch_bytes(
            url: &str,
            max_bytes: Option<u64>,
            cancel: &AtomicBool,
        ) -> Result<Vec<u8>, String> {
            let mut out = Vec::new();
            get_stream(url, cancel, max_bytes, |chunk| {
                out.extend_from_slice(chunk);
                Ok(())
            })?;
            Ok(out)
        }
    }

    // -----------------------------------------------------------------------
    // Local paths, cache and 7-Zip extraction.
    // -----------------------------------------------------------------------
    fn exe_dir() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    fn append_destination_segments(mut out: PathBuf, dest: &str) -> PathBuf {
        let Some(rest) = dest.strip_prefix('/') else {
            return out;
        };
        for seg in rest.split('/') {
            if seg.is_empty() || seg == "." || seg == ".." {
                continue;
            }
            if seg.contains('\\') || seg.contains(':') || seg.contains('\0') {
                continue;
            }
            out.push(seg);
        }
        out
    }

    #[allow(dead_code)]
    fn resolve_destination(dest: &str) -> PathBuf {
        append_destination_segments(exe_dir(), dest)
    }

    /// Destination root for file sync, entirely JSON-driven:
    ///   `DownloadDir` > `InstallDir` > single DSA Next install dir.
    /// The manifest's `destination_path` segments are appended relative to it.
    /// Never writes into `C:\ProgramData\DSA`.
    fn resolve_install_destination(dest: &str) -> PathBuf {
        let root = super::dsa_state::get("DownloadDir")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| super::wsa_settings::refresh_wsa_install_root())
            .unwrap_or_else(super::dsa_state::home_dir);
        append_destination_segments(root, dest)
    }

    fn safe_relative(path: &str) -> Option<PathBuf> {
        let mut out = PathBuf::new();
        let mut any = false;
        for seg in path.split('/') {
            if seg.is_empty() {
                continue;
            }
            if seg == "." || seg == ".." {
                return None;
            }
            if seg.contains('\\') || seg.contains(':') || seg.contains('\0') {
                return None;
            }
            out.push(seg);
            any = true;
        }
        if any {
            Some(out)
        } else {
            None
        }
    }

    /// Cheap metadata snapshot of the install tree used by the change watcher
    /// to notice added, deleted, modified, moved or renamed files without
    /// re-verifying every signature on a timer.
    fn scan_watch_tree(root: &Path) -> Vec<WatchEntry> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        'walk: while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(md) = fs::symlink_metadata(&path) else {
                    continue;
                };
                let ft = md.file_type();
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                if ft.is_dir() {
                    if ft.is_symlink() {
                        continue;
                    }
                    out.push(WatchEntry {
                        path: rel,
                        is_dir: true,
                        len: 0,
                        mtime: md.modified().ok(),
                    });
                    if out.len() >= 20_000 {
                        break 'walk;
                    }
                    stack.push(path);
                } else if ft.is_file() {
                    out.push(WatchEntry {
                        path: rel,
                        is_dir: false,
                        len: md.len(),
                        mtime: md.modified().ok(),
                    });
                    if out.len() >= 20_000 {
                        break 'walk;
                    }
                }
            }
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }

    fn manifest_watch_sig(mf: &Manifest) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for f in &mf.files {
            f.path.hash(&mut hasher);
            f.destination_path.hash(&mut hasher);
            f.version.hash(&mut hasher);
            f.product_version.hash(&mut hasher);
            f.modified_at.hash(&mut hasher);
            f.archive_size.hash(&mut hasher);
            f.archive_sha256.hash(&mut hasher);
            f.size.hash(&mut hasher);
            f.sha256.hash(&mut hasher);
            f.metadata_signature.hash(&mut hasher);
            f.content_signature.hash(&mut hasher);
            f.v3_container.hash(&mut hasher);
            f.file_signed.hash(&mut hasher);
        }
        hasher.finish()
    }

    fn find_7z_exe() -> Option<PathBuf> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        let exe = exe_dir();
        candidates.push(exe.join("assets").join("7z.exe"));
        candidates.push(exe.join("7z.exe"));
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("assets").join("7z.exe"));
            candidates.push(cwd.join("7z.exe"));
            if let Some(parent) = cwd.parent() {
                candidates.push(parent.join("assets").join("7z.exe"));
            }
        }
        if let Some(root) = option_env!("CARGO_MANIFEST_DIR") {
            candidates.push(Path::new(root).join("assets").join("7z.exe"));
        }
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(pf) = std::env::var_os(var) {
                candidates.push(PathBuf::from(pf).join("7-Zip").join("7z.exe"));
            }
        }
        candidates.into_iter().find(|p| p.is_file())
    }

    /// Extract the combined 7z archive directly into the destination folder
    /// (no temporary extraction directory). If the archive's single file has a
    /// different name than the destination basename, move it into place.
    fn extract_into_destination(
        seven: Option<&Path>,
        archive: &Path,
        target: &Path,
        archive_name: &str,
    ) -> Result<(), String> {
        let Some(seven) = seven else {
            return Err("7z.exe not found".into());
        };
        let Some(parent) = target.parent() else {
            return Err("Invalid destination path".into());
        };
        let produced = parent.join(archive_name);
        let mut last_err = String::new();
        for attempt in 0..4 {
            let _ = kill_processes_using(target);
            if produced.as_path() != target {
                let _ = kill_processes_using(&produced);
            }
            if attempt > 0 {
                thread::sleep(Duration::from_millis(180));
            }
            let status = Command::new(seven)
                .arg("x")
                .arg(archive)
                .arg(format!("-o{}", parent.display()))
                .arg("-aoa")
                .arg("-y")
                .arg("-bso0")
                .arg("-bsp0")
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            match status {
                Ok(s) if s.success() => {
                    if produced.as_path() == target {
                        if produced.is_file() {
                            return Ok(());
                        }
                        return Err("Archive contained no file".into());
                    }
                    if produced.is_file() {
                        return install_replacing_locked(&produced, target);
                    }
                    if target.is_file() {
                        return Ok(());
                    }
                    return Err("Archive contained no file".into());
                }
                Ok(s) => {
                    last_err = format!("7z failed ({})", s.code().unwrap_or(-1));
                }
                Err(e) => return Err(format!("launch 7z: {}", e)),
            }
        }
        Err(if last_err.is_empty() {
            "extraction failed".into()
        } else {
            last_err
        })
    }

    // -----------------------------------------------------------------------
    // Locked-file replacement: find processes holding a destination file via
    // Restart Manager, terminate them, then retry the atomic replace.
    // -----------------------------------------------------------------------
    const PROCESS_TERMINATE: u32 = 0x0001;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const ERROR_MORE_DATA: u32 = 234;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmUniqueProcess {
        pid: u32,
        start_time_low: u32,
        start_time_high: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmProcessInfo {
        process: RmUniqueProcess,
        app_name: [u16; 256],
        service_short_name: [u16; 64],
        application_type: u32,
        app_status: u32,
        ts_session_id: u32,
        restartable: i32,
    }

    #[cfg(target_os = "windows")]
#[link(name = "rstrtmgr")]
    extern "system" {
        fn RmStartSession(session: *mut u32, flags: u32, key: *mut u16) -> u32;
        fn RmRegisterResources(
            session: u32,
            n_files: u32,
            files: *const *const u16,
            n_apps: u32,
            apps: *const c_void,
            n_services: u32,
            services: *const c_void,
        ) -> u32;
        fn RmGetList(
            session: u32,
            needed: *mut u32,
            count: *mut u32,
            info: *mut RmProcessInfo,
            reboot_reasons: *mut u32,
        ) -> u32;
        fn RmEndSession(session: u32) -> u32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn TerminateProcess(handle: *mut c_void, code: u32) -> i32;
        fn WaitForSingleObject(handle: *mut c_void, millis: u32) -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn kill_processes_using(path: &Path) -> usize {
        let mut session = 0u32;
        let mut key = [0u16; 33];
        let rc = unsafe { RmStartSession(&mut session, 0, key.as_mut_ptr()) };
        if rc != 0 {
            return 0;
        }
        let wide_path: Vec<u16> = path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let files = [wide_path.as_ptr()];
        let _ = unsafe {
            RmRegisterResources(
                session,
                1,
                files.as_ptr(),
                0,
                std::ptr::null(),
                0,
                std::ptr::null(),
            )
        };
        let mut needed = 0u32;
        let mut count = 0u32;
        let mut reasons = 0u32;
        let mut rc = unsafe {
            RmGetList(
                session,
                &mut needed,
                &mut count,
                std::ptr::null_mut(),
                &mut reasons,
            )
        };
        if rc == 0 && needed == 0 {
            let _ = unsafe { RmEndSession(session) };
            return 0;
        }
        if rc != ERROR_MORE_DATA && rc != 0 {
            let _ = unsafe { RmEndSession(session) };
            return 0;
        }
        if needed == 0 {
            let _ = unsafe { RmEndSession(session) };
            return 0;
        }
        let zero = RmProcessInfo {
            process: RmUniqueProcess {
                pid: 0,
                start_time_low: 0,
                start_time_high: 0,
            },
            app_name: [0u16; 256],
            service_short_name: [0u16; 64],
            application_type: 0,
            app_status: 0,
            ts_session_id: 0,
            restartable: 0,
        };
        let mut infos = vec![zero; needed as usize];
        count = needed;
        rc = unsafe {
            RmGetList(
                session,
                &mut needed,
                &mut count,
                infos.as_mut_ptr(),
                &mut reasons,
            )
        };
        let mut killed = 0usize;
        if rc == 0 {
            let me = std::process::id();
            for info in infos.iter().take(count as usize) {
                let pid = info.process.pid;
                if pid == 0 || pid == 4 || pid == me {
                    continue;
                }
                unsafe {
                    let handle = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, pid);
                    if !handle.is_null() {
                        if TerminateProcess(handle, 1) != 0 {
                            killed += 1;
                        }
                        let _ = WaitForSingleObject(handle, 1500);
                        let _ = CloseHandle(handle);
                    }
                }
            }
        }
        let _ = unsafe { RmEndSession(session) };
        killed
    }

    fn install_replacing_locked(tmp: &Path, dst: &Path) -> Result<(), String> {
        let mut last_err = String::new();
        for attempt in 0..4 {
            if attempt > 0 {
                let killed = kill_processes_using(dst);
                thread::sleep(Duration::from_millis(if killed > 0 { 180 } else { 120 }));
            }
            if dst.exists() {
                if let Err(e) = fs::remove_file(dst) {
                    last_err = format!("replace destination: {}", e);
                    continue;
                }
            }
            match fs::rename(tmp, dst) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    last_err = format!("install destination: {}", e);
                    if tmp.exists() && fs::copy(tmp, dst).is_ok() {
                        let _ = fs::remove_file(tmp);
                        return Ok(());
                    }
                }
            }
        }
        if last_err.is_empty() {
            last_err = "install destination failed".into();
        }
        Err(last_err)
    }

    // -----------------------------------------------------------------------
    // UI-facing state and background workers.
    // -----------------------------------------------------------------------
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Phase {
        Idle,
        Checking,
        Ready,
        Syncing,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum EntryStatus {
        Verified,
        Missing,
        Invalid,
        Update,
        Downgrade,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum ViewMode {
        Install,
        Update,
    }

    #[derive(Clone)]
    pub struct Entry {
        pub display_name: String,
        pub display_folder: String,
        pub manifest: ManifestFile,
        pub status: EntryStatus,
        pub local_path: PathBuf,
    }

    /// Human-readable file name (basename only, never the folder).
    fn display_file_name(path: &str, fallback: &str) -> String {
        path.rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(fallback)
            .replace("%20", " ")
    }

    /// Repository-relative folder shown beside the file name ("Root" for
    /// files stored directly in the manifest destination root).
    fn display_relative_folder(path: &str) -> String {
        match path.rfind('/') {
            Some(p) if p > 0 => path[..p].replace("%20", " "),
            _ => "Root".to_string(),
        }
    }

    #[derive(Clone, PartialEq, Eq)]
    struct WatchEntry {
        path: String,
        is_dir: bool,
        len: u64,
        mtime: Option<std::time::SystemTime>,
    }

    #[derive(Clone, Default)]
    pub struct RowProgress {
        pub active: bool,
        pub label: String,
        pub fraction: f32,
        pub error: Option<String>,
        pub bytes_total: u64,
        pub bytes_done: u64,
    }

    #[derive(Default)]
    pub struct UiAction {
        pub start_all: bool,
        pub start_single: Option<usize>,
        pub recheck: bool,
        pub refresh: bool,
        pub scroll_delta: f32,
        pub list_max: Option<f32>,
    }

    enum RowState {
        Active {
            label: String,
            fraction: f32,
            bytes_done: Option<u64>,
        },
        Done {
            status: EntryStatus,
        },
        Failed {
            message: String,
            status: EntryStatus,
        },
    }

    enum Event {
        CheckStart {
            gen: u64,
            refresh: bool,
            online: Option<bool>,
            manifest: Option<Manifest>,
            destination_root: PathBuf,
            error: Option<String>,
        },
        CheckEntry {
            gen: u64,
            entry: Entry,
        },
        CheckDone {
            gen: u64,
            refresh: bool,
            online: Option<bool>,
            error: Option<String>,
            auto_update: bool,
            auto_fix: bool,
        },
        Row {
            gen: u64,
            index: usize,
            update: RowState,
        },
        FileFinished {
            gen: u64,
            index: usize,
            cancelled: bool,
        },
    }

    struct SyncTarget {
        index: usize,
        file: ManifestFile,
        local_path: PathBuf,
        status: EntryStatus,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum UpdateApplyAction {
        Update,
        Downgrade,
    }

    pub struct State {
        pub phase: Phase,
        pub online: Option<bool>,
        pub manifest: Option<Manifest>,
        pub destination_root: Option<PathBuf>,
        pub entries: Vec<Entry>,
        pub row_progress: Vec<RowProgress>,
        pub verified_count: usize,
        pub missing_count: usize,
        pub invalid_count: usize,
        pub update_count: usize,
        pub downgrade_count: usize,
        pub overall_progress: f32,
        pub list_scroll: f32,
        pub list_max_scroll: f32,
        pub error: Option<String>,
        pub last_error: Option<String>,
        pub copied_previous: usize,
        pub last_check: Option<Instant>,
        pub last_update_check: Option<Instant>,
        pub refreshing: bool,
        pub check_auto: bool,
        pending_auto_sync: bool,
        pending_auto_fix: bool,
        pending_check_resume: bool,
        pub auto_update: bool,
        /// Show me update: background-check only, publish the available
        /// update/downgrade state to the registry bridge for DsaNext.
        pub show_me_update: bool,
        /// Explicit DsaNext request read from the registry (UpdateNow /
        /// DowngradeNow); applied once the manifest/check data is available.
        pending_update_action: Option<UpdateApplyAction>,
        update_action_syncing: bool,
        action_finished: bool,
        bridge_last_poll: Option<Instant>,
        pub auto_fix: bool,
        pub auto_fix_interval: f32,
        pub wsa_installed: bool,
        watch_root: Option<PathBuf>,
        watch_tree: Vec<WatchEntry>,
        watch_manifest_sig: u64,
        watch_pending: Option<Instant>,
        watch_last_scan: Option<Instant>,
        watch_resync: bool,
        tx: Sender<Event>,
        rx: Receiver<Event>,
        sync_gen: u64,
        check_gen: u64,
        sync_cancel: Arc<AtomicBool>,
        check_cancel: Option<Arc<AtomicBool>>,
        sync_scope: Vec<bool>,
        sync_frac: Vec<f32>,
        speed_counter: Arc<AtomicU64>,
        speed_last_time: Option<Instant>,
        speed_last_bytes: u64,
        speed_bps: f64,
        eta_secs: Option<f64>,
    }

    impl State {
        pub fn new() -> Self {
            let (tx, rx) = mpsc::channel();
            Self {
                phase: Phase::Idle,
                online: None,
                manifest: None,
                destination_root: None,
                entries: Vec::new(),
                row_progress: Vec::new(),
                verified_count: 0,
                missing_count: 0,
                invalid_count: 0,
                update_count: 0,
                downgrade_count: 0,
                overall_progress: 0.0,
                list_scroll: 0.0,
                list_max_scroll: 0.0,
                error: None,
                last_error: None,
                copied_previous: 0,
                last_check: None,
                last_update_check: None,
                refreshing: false,
                check_auto: false,
                pending_auto_sync: false,
                pending_auto_fix: false,
                pending_check_resume: false,
                auto_update: false,
                show_me_update: false,
                pending_update_action: None,
                update_action_syncing: false,
                action_finished: false,
                bridge_last_poll: None,
                auto_fix: false,
                auto_fix_interval: 1.0,
                wsa_installed: false,
                watch_root: None,
                watch_tree: Vec::new(),
                watch_manifest_sig: 0,
                watch_pending: None,
                watch_last_scan: None,
                watch_resync: false,
                tx,
                rx,
                sync_gen: 0,
                check_gen: 0,
                sync_cancel: Arc::new(AtomicBool::new(false)),
                check_cancel: None,
                sync_scope: Vec::new(),
                sync_frac: Vec::new(),
                speed_counter: Arc::new(AtomicU64::new(0)),
                speed_last_time: None,
                speed_last_bytes: 0,
                speed_bps: 0.0,
                eta_secs: None,
            }
        }

        fn cancel_check(&mut self) {
            if let Some(c) = self.check_cancel.take() {
                c.store(true, Ordering::Relaxed);
            }
            self.refreshing = false;
        }

        fn cancel_sync(&mut self) {
            self.sync_cancel.store(true, Ordering::Relaxed);
            self.sync_cancel = Arc::new(AtomicBool::new(false));
            self.sync_gen = self.sync_gen.wrapping_add(1);
        }

        pub fn reset(&mut self) {
            self.cancel_check();
            self.sync_cancel.store(true, Ordering::Relaxed);
            *self = Self::new();
        }

        /// Mirror the persisted `ShowMeUpdate` toggle into the background
        /// checker. Enabling triggers an immediate check; disabling clears the
        /// published update notice but never touches an explicit apply request
        /// already written by DsaNext.
        pub fn set_show_me_update(&mut self, enabled: bool) {
            if self.show_me_update == enabled {
                return;
            }
            self.show_me_update = enabled;
            if enabled {
                self.last_update_check = None;
            } else {
                super::update_bridge::clear_notice();
            }
        }

        /// Poll DsaNext's registry commands (UpdateNow / DowngradeNow).
        /// Throttled so the UI can call tick every frame without hammering the
        /// registry. DsaNext never deletes registry values; DSA Next clears
        /// the request + notice after the apply completes.
        fn poll_update_commands(&mut self) {
            let now = Instant::now();
            let due = self
                .bridge_last_poll
                .map_or(true, |t| now.saturating_duration_since(t) >= Duration::from_millis(300));
            if !due {
                return;
            }
            self.bridge_last_poll = Some(now);
            if self.pending_update_action.is_some() || self.update_action_syncing {
                return;
            }
            if super::update_bridge::read_update_now() {
                self.pending_update_action = Some(UpdateApplyAction::Update);
            } else if super::update_bridge::read_downgrade_now() {
                self.pending_update_action = Some(UpdateApplyAction::Downgrade);
            }
        }

        fn finish_update_action(&mut self) {
            self.pending_update_action = None;
            self.update_action_syncing = false;
            self.action_finished = true;
            super::update_bridge::clear_notice();
            super::update_bridge::clear_commands();
            super::update_bridge::clear_snooze();
            self.last_update_check = Some(Instant::now());
        }

        /// Drive an explicit Update Now / Downgrade Now request from the
        /// registry through the existing verified sync engine. If no manifest
        /// or a check is still needed, fetch/check first and apply once Ready.
        fn drive_update_action(&mut self) {
            let Some(action) = self.pending_update_action else {
                return;
            };
            if self.update_action_syncing {
                if self.phase == Phase::Ready
                    && !self.row_progress.iter().any(|r| r.active)
                {
                    self.finish_update_action();
                }
                return;
            }
            match self.phase {
                Phase::Checking | Phase::Syncing => return,
                _ => {}
            }
            if self.online == Some(false)
                || self.manifest.is_none()
                || self.destination_root.is_none()
            {
                let due = self
                    .last_check
                    .map_or(true, |t| t.elapsed() >= Duration::from_secs(5));
                if due {
                    self.start_check(false);
                }
                return;
            }
            let started = match action {
                UpdateApplyAction::Update => self.start_sync(None, true, false, false),
                UpdateApplyAction::Downgrade => self.start_sync(None, false, false, true),
            };
            if started {
                self.update_action_syncing = true;
            } else {
                self.finish_update_action();
            }
        }

        /// Publish (or clear) the Show me update registry notice for
        /// DsaNext based on the latest completed check. Critical only ever
        /// comes from update entries; downgrades are user-choice and never
        /// critical. DsaNext snoozes using UpdateDuration (manifest
        /// `update_duration`, default 24h) and honors UpdateLaterUntil.
        fn publish_show_me_notice(&mut self) {
            if !self.show_me_update || !self.wsa_installed {
                super::update_bridge::clear_notice();
                return;
            }
            if self.pending_update_action.is_some() || self.update_action_syncing {
                return;
            }
            if self.pending_auto_sync && self.auto_update {
                // Auto Update is about to apply; the separate Show me update
                // prompt must not flash for an update already being applied.
                return;
            }
            if self.online == Some(false) || self.manifest.is_none() {
                super::update_bridge::clear_notice();
                return;
            }
            let mut update_available = false;
            let mut critical = false;
            let mut downgrade_available = false;
            let mut fix_updates = false;
            let mut version_updates = false;
            for e in &self.entries {
                match e.status {
                    EntryStatus::Update => {
                        update_available = true;
                        if e.manifest.critical {
                            critical = true;
                        }
                        if let Some(local_version) =
                            read_embedded_footer_version(&e.local_path, &e.manifest)
                        {
                            if compare_version_strings(&local_version, &e.manifest.version)
                                == std::cmp::Ordering::Equal
                            {
                                fix_updates = true;
                            } else {
                                version_updates = true;
                            }
                        } else {
                            version_updates = true;
                        }
                    }
                    EntryStatus::Downgrade => downgrade_available = true,
                    _ => {}
                }
            }
            if !update_available && !downgrade_available {
                super::update_bridge::clear_notice();
                return;
            }
            if !update_available {
                critical = false;
            }
            // Update Later wrote a deadline: do not trigger/show a fresh
            // notice during the snooze window. Existing notice keys stay put
            // so DsaNext (which also hides while snoozed) can show again
            // once the deadline passes.
            if super::update_bridge::unix_now() < super::update_bridge::read_snooze_until() {
                return;
            }
            let fix_only = fix_updates && !version_updates;
            let (message, duration_secs) = self
                .manifest
                .as_ref()
                .map(|m| (m.update_statement(fix_only).to_string(), m.update_duration))
                .unwrap_or_else(|| (String::new(), DEFAULT_UPDATE_DURATION_SECS));
            super::update_bridge::write_notice(
                update_available,
                downgrade_available,
                critical,
                &message,
                duration_secs,
            );
        }

        fn is_active(&self, index: usize) -> bool {
            self.row_progress
                .get(index)
                .is_some_and(|rp| rp.active)
        }

        fn recompute_overall(&mut self) {
            let mut sum = 0.0_f32;
            let mut count = 0usize;
            for (i, in_scope) in self.sync_scope.iter().enumerate() {
                if *in_scope {
                    sum += self.sync_frac.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    count += 1;
                }
            }
            self.overall_progress = if count > 0 {
                (sum / count as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
        }

        pub fn destination_display(&self) -> String {
            self.destination_root
                .clone()
                .unwrap_or_else(exe_dir)
                .display()
                .to_string()
        }

        /// Delete `.bak` update backups from the WSA installation tree.
        /// `min_age = None` removes every backup (manual cleanup); otherwise
        /// only backups at least that old are removed (Auto Cleanup).
        pub fn cleanup_backup_files(&self, min_age: Option<Duration>) -> usize {
            let root = self
                .destination_root
                .clone()
                .or_else(super::wsa_settings::wsa_install_root)
                .unwrap_or_else(exe_dir);
            cleanup_bak_files(&root, min_age)
        }

        pub fn speed_text(&self) -> String {
            format_speed(self.speed_bps)
        }

        pub fn eta_text(&self) -> String {
            match self.eta_secs {
                Some(s) if self.speed_bps > 1.0 || s <= 0.0 => format_eta(s),
                _ => "--".to_string(),
            }
        }

        fn recount(&mut self) {
            self.verified_count = self
                .entries
                .iter()
                .filter(|e| e.status == EntryStatus::Verified)
                .count();
            self.missing_count = self
                .entries
                .iter()
                .filter(|e| e.status == EntryStatus::Missing)
                .count();
            self.invalid_count = self
                .entries
                .iter()
                .filter(|e| e.status == EntryStatus::Invalid)
                .count();
            self.update_count = self
                .entries
                .iter()
                .filter(|e| e.status == EntryStatus::Update)
                .count();
            self.downgrade_count = self
                .entries
                .iter()
                .filter(|e| e.status == EntryStatus::Downgrade)
                .count();
        }

        pub fn start_check(&mut self, auto: bool) {
            self.cancel_check();
            self.cancel_sync();
            self.phase = Phase::Checking;
            self.online = None;
            self.manifest = None;
            self.destination_root = None;
            self.entries.clear();
            self.row_progress.clear();
            self.verified_count = 0;
            self.missing_count = 0;
            self.invalid_count = 0;
            self.update_count = 0;
            self.downgrade_count = 0;
            self.overall_progress = 0.0;
            self.list_scroll = 0.0;
            self.list_max_scroll = 0.0;
            self.error = None;
            self.last_error = None;
            self.copied_previous = 0;
            self.refreshing = false;
            self.check_auto = auto;
            self.pending_auto_sync = false;
            self.pending_auto_fix = false;
            self.pending_check_resume = false;
            self.sync_scope.clear();
            self.sync_frac.clear();
            self.speed_counter = Arc::new(AtomicU64::new(0));
            self.speed_last_time = None;
            self.speed_last_bytes = 0;
            self.speed_bps = 0.0;
            self.eta_secs = None;
            self.check_gen = self.check_gen.wrapping_add(1);
            let gen = self.check_gen;
            let cancel = Arc::new(AtomicBool::new(false));
            self.check_cancel = Some(cancel.clone());
            let tx = self.tx.clone();
            thread::spawn(move || {
                run_check(&cancel, &tx, gen, false, auto, false, None);
            });
        }

        /// Refresh button: clear the entire list view immediately, fetch a
        /// fresh manifest JSON from GitHub, and run a full fresh verification
        /// against that online manifest only. Offline/fetch errors leave the
        /// list empty and show the offline state; no cached/disk manifest is
        /// ever consulted.
        pub fn start_refresh(&mut self, auto_fix: bool) {
            if self.refreshing {
                return;
            }
            self.cancel_check();
            self.cancel_sync();
            self.phase = Phase::Checking;
            self.online = None;
            self.manifest = None;
            self.destination_root = None;
            self.entries.clear();
            self.row_progress.clear();
            self.verified_count = 0;
            self.missing_count = 0;
            self.invalid_count = 0;
            self.update_count = 0;
            self.downgrade_count = 0;
            self.overall_progress = 0.0;
            self.list_scroll = 0.0;
            self.list_max_scroll = 0.0;
            self.error = None;
            self.last_error = None;
            self.copied_previous = 0;
            self.check_auto = false;
            self.pending_auto_sync = false;
            self.pending_auto_fix = false;
            self.pending_check_resume = false;
            self.sync_scope.clear();
            self.sync_frac.clear();
            self.speed_counter = Arc::new(AtomicU64::new(0));
            self.speed_last_time = None;
            self.speed_last_bytes = 0;
            self.speed_bps = 0.0;
            self.eta_secs = None;
            self.check_gen = self.check_gen.wrapping_add(1);
            let gen = self.check_gen;
            self.refreshing = true;
            let cancel = Arc::new(AtomicBool::new(false));
            self.check_cancel = Some(cancel.clone());
            let tx = self.tx.clone();
            thread::spawn(move || {
                // Pass refresh=false so CheckStart/CheckDone use the full
                // fresh-list path rather than the in-place local-check merge.
                run_check(&cancel, &tx, gen, false, false, auto_fix, None);
            });
        }

        /// Automatic local file check against the current in-memory manifest.
        /// Does not fetch the remote manifest JSON and streams entries
        /// one-by-one into the list.
        pub fn start_local_check(&mut self, auto_fix: bool) -> bool {
            if self.refreshing || matches!(self.phase, Phase::Checking | Phase::Syncing) {
                return false;
            }
            let Some(mf) = self.manifest.clone() else {
                return false;
            };
            self.cancel_check();
            self.phase = Phase::Checking;
            self.pending_check_resume = false;
            self.error = None;
            self.check_gen = self.check_gen.wrapping_add(1);
            let gen = self.check_gen;
            let cancel = Arc::new(AtomicBool::new(false));
            self.check_cancel = Some(cancel.clone());
            let tx = self.tx.clone();
            thread::spawn(move || {
                run_check(&cancel, &tx, gen, true, false, auto_fix, Some(mf));
            });
            true
        }

        pub fn start_sync(
            &mut self,
            only: Option<usize>,
            auto_updates_only: bool,
            missing_only: bool,
            downgrades_only: bool,
        ) -> bool {
            if self.phase == Phase::Idle || self.online == Some(false) {
                return false;
            }
            if self.manifest.is_none() || self.destination_root.is_none() {
                return false;
            }
            let mut targets: Vec<SyncTarget> = Vec::new();
            match only {
                Some(i) => {
                    if self.is_active(i) {
                        return false;
                    }
                    if let Some(e) = self.entries.get(i) {
                        if e.status != EntryStatus::Verified
                            && !(downgrades_only && e.status != EntryStatus::Downgrade)
                        {
                            targets.push(SyncTarget {
                                index: i,
                                file: e.manifest.clone(),
                                local_path: e.local_path.clone(),
                                status: e.status,
                            });
                        }
                    }
                }
                None => {
                    for (i, e) in self.entries.iter().enumerate() {
                        if e.status == EntryStatus::Verified || self.is_active(i) {
                            continue;
                        }
                        if auto_updates_only && e.status != EntryStatus::Update {
                            continue;
                        }
                        if missing_only
                            && !matches!(
                                e.status,
                                EntryStatus::Missing | EntryStatus::Invalid
                            )
                        {
                            continue;
                        }
                        if downgrades_only && e.status != EntryStatus::Downgrade {
                            continue;
                        }
                        targets.push(SyncTarget {
                            index: i,
                            file: e.manifest.clone(),
                            local_path: e.local_path.clone(),
                            status: e.status,
                        });
                    }
                }
            }
            if targets.is_empty() {
                return false;
            }
            if self.phase == Phase::Checking {
                // Already-known Missing/Invalid/Update rows stay actionable
                // while a scan is running: stop the scan, start the requested
                // download immediately, and resume the scan once sync ends.
                self.cancel_check();
                self.check_gen = self.check_gen.wrapping_add(1);
                self.pending_check_resume = true;
            }
            let starting_new = self.phase != Phase::Syncing;
            if starting_new {
                self.sync_scope = vec![false; self.entries.len()];
                self.sync_frac = vec![0.0; self.entries.len()];
                self.overall_progress = 0.0;
                self.speed_counter = Arc::new(AtomicU64::new(0));
                self.speed_last_time = None;
                self.speed_last_bytes = 0;
                self.speed_bps = 0.0;
                self.eta_secs = None;
            }
            if self.row_progress.len() != self.entries.len() {
                self.row_progress = vec![RowProgress::default(); self.entries.len()];
            }
            if self.sync_scope.len() != self.entries.len() {
                self.sync_scope.resize(self.entries.len(), false);
            }
            if self.sync_frac.len() != self.entries.len() {
                self.sync_frac.resize(self.entries.len(), 0.0);
            }
            for target in &targets {
                let i = target.index;
                let total = if target.file.archive_size > 0 {
                    target.file.archive_size
                } else {
                    target.file.size
                };
                if let Some(rp) = self.row_progress.get_mut(i) {
                    rp.active = true;
                    rp.label = "Queued".to_string();
                    rp.fraction = 0.0;
                    rp.error = None;
                    rp.bytes_total = total;
                    rp.bytes_done = 0;
                }
                if let Some(scope) = self.sync_scope.get_mut(i) {
                    *scope = true;
                }
                if let Some(frac) = self.sync_frac.get_mut(i) {
                    *frac = 0.0;
                }
            }
            self.phase = Phase::Syncing;
            self.last_error = None;
            self.recompute_overall();
            let gen = self.sync_gen;
            let cancel = self.sync_cancel.clone();
            let tx = self.tx.clone();
            let counter = self.speed_counter.clone();
            thread::spawn(move || {
                run_sync(targets, cancel, tx, gen, counter);
            });
            true
        }

        fn apply_check_start(
            &mut self,
            refresh: bool,
            online: Option<bool>,
            manifest: Option<Manifest>,
            destination_root: PathBuf,
            error: Option<String>,
        ) {
            if let Some(o) = online {
                self.online = Some(o);
            }
            self.error = error;
            self.destination_root = Some(destination_root);
            if manifest.is_some() || !refresh {
                self.manifest = manifest;
            }
            if !refresh {
                // Fresh check: entries are streamed in one-by-one as they are
                // verified instead of being swapped in all at once.
                self.entries.clear();
                self.row_progress.clear();
                self.sync_scope.clear();
                self.sync_frac.clear();
                self.recount();
                self.phase = Phase::Checking;
            }
        }

        fn apply_check_entry(&mut self, entry: Entry) {
            if let Some(idx) = self
                .entries
                .iter()
                .position(|e| e.manifest.path == entry.manifest.path)
            {
                let active = self
                    .row_progress
                    .get(idx)
                    .is_some_and(|r| r.active);
                if !active {
                    self.entries[idx] = entry;
                    if let Some(rp) = self.row_progress.get_mut(idx) {
                        *rp = RowProgress::default();
                    }
                }
            } else {
                self.entries.push(entry);
                self.row_progress.push(RowProgress::default());
                self.sync_scope.push(false);
                self.sync_frac.push(0.0);
            }
            let n = self.entries.len();
            if self.row_progress.len() < n {
                self.row_progress.resize(n, RowProgress::default());
            }
            if self.sync_scope.len() < n {
                self.sync_scope.resize(n, false);
            }
            if self.sync_frac.len() < n {
                self.sync_frac.resize(n, 0.0);
            }
            self.recount();
        }

        fn apply_check_done(
            &mut self,
            refresh: bool,
            online: Option<bool>,
            error: Option<String>,
            auto_update: bool,
            auto_fix: bool,
        ) {
            if let Some(o) = online {
                self.online = Some(o);
            }
            self.error = error;
            self.refreshing = false;
            self.last_check = Some(Instant::now());
            if auto_update || self.show_me_update {
                self.last_update_check = Some(Instant::now());
            }
            if refresh {
                if let Some(mf) = self.manifest.as_ref() {
                    let keep_paths: std::collections::HashSet<String> =
                        mf.files.iter().map(|f| f.path.clone()).collect();
                    let n = self.entries.len();
                    let mut keep: Vec<bool> = Vec::with_capacity(n);
                    for i in 0..n {
                        let active = self
                            .row_progress
                            .get(i)
                            .is_some_and(|r| r.active);
                        keep.push(active || keep_paths.contains(&self.entries[i].manifest.path));
                    }
                    if keep.iter().any(|k| !*k) {
                        let old_entries = std::mem::take(&mut self.entries);
                        let old_rows = std::mem::take(&mut self.row_progress);
                        let old_scope = std::mem::take(&mut self.sync_scope);
                        let old_frac = std::mem::take(&mut self.sync_frac);
                        for (i, e) in old_entries.into_iter().enumerate() {
                            if keep.get(i).copied().unwrap_or(true) {
                                self.entries.push(e);
                                self.row_progress
                                    .push(old_rows.get(i).cloned().unwrap_or_default());
                                self.sync_scope
                                    .push(old_scope.get(i).copied().unwrap_or(false));
                                self.sync_frac
                                    .push(old_frac.get(i).copied().unwrap_or(0.0));
                            }
                        }
                    }
                }
                let n = self.entries.len();
                if self.row_progress.len() != n {
                    self.row_progress.resize(n, RowProgress::default());
                }
                if self.sync_scope.len() != n {
                    self.sync_scope.resize(n, false);
                }
                if self.sync_frac.len() != n {
                    self.sync_frac.resize(n, 0.0);
                }
                self.recount();
                self.recompute_overall();
                let any_active = self.row_progress.iter().any(|r| r.active);
                self.phase = if any_active {
                    Phase::Syncing
                } else {
                    Phase::Ready
                };
                self.pending_auto_fix = auto_fix
                    && self.auto_fix
                    && self.wsa_installed
                    && (self.missing_count > 0 || self.invalid_count > 0);
            } else {
                let n = self.entries.len();
                if self.row_progress.len() != n {
                    self.row_progress.resize(n, RowProgress::default());
                }
                if self.sync_scope.len() != n {
                    self.sync_scope.resize(n, false);
                }
                if self.sync_frac.len() != n {
                    self.sync_frac.resize(n, 0.0);
                }
                self.recount();
                self.phase = Phase::Ready;
                self.last_error = None;
                self.copied_previous = 0;
                self.overall_progress = 0.0;
                self.list_scroll = 0.0;
                self.list_max_scroll = 0.0;
                self.pending_auto_sync = auto_update && self.update_count > 0;
                self.pending_auto_fix = self.auto_fix
                    && self.wsa_installed
                    && (self.missing_count > 0 || self.invalid_count > 0);
            }
            self.publish_show_me_notice();
        }

        fn handle_event(&mut self, ev: Event) {
            match ev {
                Event::CheckStart {
                    gen,
                    refresh,
                    online,
                    manifest,
                    destination_root,
                    error,
                } => {
                    if gen != self.check_gen {
                        return;
                    }
                    self.apply_check_start(refresh, online, manifest, destination_root, error);
                }
                Event::CheckEntry { gen, entry } => {
                    if gen != self.check_gen {
                        return;
                    }
                    self.apply_check_entry(entry);
                }
                Event::CheckDone {
                    gen,
                    refresh,
                    online,
                    error,
                    auto_update,
                    auto_fix,
                } => {
                    if gen != self.check_gen {
                        return;
                    }
                    self.apply_check_done(refresh, online, error, auto_update, auto_fix);
                }
                Event::Row { gen, index, update } => {
                    if gen != self.sync_gen {
                        return;
                    }
                    match update {
                        RowState::Active {
                            label,
                            fraction,
                            bytes_done,
                        } => {
                            let frac = fraction.clamp(0.0, 1.0);
                            let fallback_total = self
                                .entries
                                .get(index)
                                .map(|e| {
                                    if e.manifest.archive_size > 0 {
                                        e.manifest.archive_size
                                    } else {
                                        e.manifest.size
                                    }
                                })
                                .unwrap_or(0);
                            if index >= self.row_progress.len() {
                                self.row_progress
                                    .resize(index + 1, RowProgress::default());
                            }
                            let rp = &mut self.row_progress[index];
                            rp.active = true;
                            rp.label = label;
                            rp.fraction = frac;
                            rp.error = None;
                            if rp.bytes_total == 0 {
                                rp.bytes_total = fallback_total;
                            }
                            if let Some(done) = bytes_done {
                                rp.bytes_done = if rp.bytes_total > 0 {
                                    done.min(rp.bytes_total)
                                } else {
                                    done
                                };
                            }
                            if frac >= 0.819 {
                                rp.bytes_done = rp.bytes_total;
                            }
                            if index >= self.sync_scope.len() {
                                self.sync_scope.resize(index + 1, false);
                            }
                            self.sync_scope[index] = true;
                            if index >= self.sync_frac.len() {
                                self.sync_frac.resize(index + 1, 0.0);
                            }
                            self.sync_frac[index] = frac;
                            self.recompute_overall();
                        }
                        RowState::Done { status } => {
                            if let Some(e) = self.entries.get_mut(index) {
                                e.status = status;
                            }
                            if let Some(rp) = self.row_progress.get_mut(index) {
                                *rp = RowProgress::default();
                            }
                            if let Some(scope) = self.sync_scope.get_mut(index) {
                                *scope = true;
                            }
                            if let Some(f) = self.sync_frac.get_mut(index) {
                                *f = 1.0;
                            }
                            self.recount();
                            self.recompute_overall();
                        }
                        RowState::Failed { message, status } => {
                            if let Some(e) = self.entries.get_mut(index) {
                                e.status = status;
                            }
                            if let Some(rp) = self.row_progress.get_mut(index) {
                                rp.active = false;
                                rp.label.clear();
                                rp.fraction = 0.0;
                                rp.bytes_total = 0;
                                rp.bytes_done = 0;
                                rp.error = Some(message.clone());
                            }
                            if let Some(scope) = self.sync_scope.get_mut(index) {
                                *scope = true;
                            }
                            if let Some(f) = self.sync_frac.get_mut(index) {
                                *f = 0.0;
                            }
                            self.last_error = Some(message);
                            self.recount();
                            self.recompute_overall();
                        }
                    }
                }
                Event::FileFinished {
                    gen,
                    index,
                    cancelled,
                } => {
                    if gen != self.sync_gen {
                        return;
                    }
                    if cancelled {
                        if let Some(rp) = self.row_progress.get_mut(index) {
                            if rp.active {
                                *rp = RowProgress::default();
                            }
                        }
                    }
                    if self.phase == Phase::Syncing
                        && !self.row_progress.iter().any(|r| r.active)
                    {
                        self.phase = Phase::Ready;
                        self.recompute_overall();
                    }
                }
            }
        }

        pub fn tick(&mut self, ctx: &egui::Context) {
            let was_syncing = self.phase == Phase::Syncing;
            self.action_finished = false;
            loop {
                match self.rx.try_recv() {
                    Ok(ev) => self.handle_event(ev),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => break,
                }
            }
            if self.pending_auto_sync && self.auto_update {
                self.pending_auto_sync = false;
                super::update_bridge::clear_notice();
                let _ = self.start_sync(None, true, false, false);
            }
            if self.pending_auto_fix && self.auto_fix && self.wsa_installed {
                self.pending_auto_fix = false;
                let _ = self.start_sync(None, false, true, false);
            }
            if self.pending_check_resume
                && !self.refreshing
                && self.manifest.is_some()
                && matches!(self.phase, Phase::Idle | Phase::Ready)
            {
                self.pending_check_resume = false;
                let _ = self.start_local_check(self.auto_fix);
            }
            self.poll_update_commands();
            self.drive_update_action();
            if was_syncing
                && self.phase != Phase::Syncing
                && self.pending_update_action.is_none()
                && !self.update_action_syncing
            {
                if self.action_finished {
                    self.action_finished = false;
                } else {
                    // A manual/auto sync finished: refresh or clear the Show
                    // me update notice so an applied update cannot linger.
                    self.publish_show_me_notice();
                }
            }
            self.poll_file_changes(ctx);
            if (self.auto_update || self.show_me_update)
                && self.wsa_installed
                && !matches!(self.phase, Phase::Checking | Phase::Syncing)
                && self.pending_update_action.is_none()
                && !self.update_action_syncing
            {
                let due = self
                    .last_update_check
                    .map_or(true, |t| t.elapsed() >= Duration::from_secs(600));
                if due {
                    self.last_update_check = Some(Instant::now());
                    self.start_check(self.auto_update);
                }
            }
            let any_active_rows = self.row_progress.iter().any(|r| r.active);
            if any_active_rows {
                let now = Instant::now();
                let cur = self.speed_counter.load(Ordering::Relaxed);
                match self.speed_last_time {
                    Some(t0) => {
                        let dt = now.duration_since(t0).as_secs_f64();
                        if dt >= 0.35 {
                            let db = cur.saturating_sub(self.speed_last_bytes);
                            let inst = db as f64 / dt.max(0.001);
                            self.speed_bps = if self.speed_bps <= 0.0 {
                                inst
                            } else {
                                self.speed_bps * 0.55 + inst * 0.45
                            };
                            self.speed_last_time = Some(now);
                            self.speed_last_bytes = cur;
                        }
                    }
                    None => {
                        self.speed_last_time = Some(now);
                        self.speed_last_bytes = cur;
                    }
                }
                let remaining: u64 = self
                    .row_progress
                    .iter()
                    .filter(|r| r.active)
                    .map(|r| r.bytes_total.saturating_sub(r.bytes_done))
                    .sum();
                self.eta_secs = if remaining == 0 {
                    Some(0.0)
                } else if self.speed_bps > 1.0 {
                    Some(remaining as f64 / self.speed_bps)
                } else {
                    None
                };
            } else {
                self.speed_bps = 0.0;
                self.speed_last_time = None;
                self.speed_last_bytes = 0;
                self.eta_secs = None;
            }
            if matches!(self.phase, Phase::Checking | Phase::Syncing) || self.refreshing {
                ctx.request_repaint_after(Duration::from_millis(50));
            } else if self.manifest.is_some() {
                // Keep the lightweight change watch ticking even while the
                // list is idle; full checks only run when a file change lands.
                let interval = Duration::from_secs_f32(self.auto_fix_interval.clamp(0.25, 5.0));
                ctx.request_repaint_after(interval);
            }
            if self.auto_update
                || self.show_me_update
                || self.pending_update_action.is_some()
                || self.update_action_syncing
            {
                // Keep the registry bridge responsive for DsaNext commands
                // even when the window is idle/minimized.
                ctx.request_repaint_after(Duration::from_millis(300));
            }
        }

        /// Change-driven automatic local check: watch the destination tree and
        /// manifest identity. A local file add/delete/modify/move (or a
        /// manifest file-list change) debounces briefly and then runs the
        /// local verification once; when nothing changed, nothing re-checks.
        fn poll_file_changes(&mut self, ctx: &egui::Context) {
            let Some(manifest_sig) = self.manifest.as_ref().map(manifest_watch_sig) else {
                self.watch_root = None;
                self.watch_tree.clear();
                self.watch_manifest_sig = 0;
                self.watch_pending = None;
                self.watch_last_scan = None;
                self.watch_resync = false;
                return;
            };
            let interval = Duration::from_secs_f32(self.auto_fix_interval.clamp(0.25, 5.0));
            if self.refreshing || matches!(self.phase, Phase::Checking | Phase::Syncing) {
                self.watch_resync = true;
                self.watch_pending = None;
                return;
            }
            if self.watch_resync {
                self.watch_resync = false;
                self.watch_pending = None;
                self.watch_root = self.destination_root.clone();
                self.watch_tree = self
                    .watch_root
                    .as_deref()
                    .map(scan_watch_tree)
                    .unwrap_or_default();
                self.watch_manifest_sig = manifest_sig;
                self.watch_last_scan = Some(Instant::now());
                return;
            }
            let due_scan = self
                .watch_last_scan
                .map_or(true, |t| t.elapsed() >= interval);
            if due_scan {
                let root = self.destination_root.clone();
                let mut changed = false;
                match root {
                    Some(root_path) => {
                        if self.watch_root.as_deref() != Some(root_path.as_path()) {
                            self.watch_root = Some(root_path.clone());
                            self.watch_tree = scan_watch_tree(&root_path);
                            self.watch_manifest_sig = manifest_sig;
                            self.watch_last_scan = Some(Instant::now());
                            self.watch_pending = None;
                            return;
                        }
                        let tree = scan_watch_tree(&root_path);
                        if tree != self.watch_tree {
                            self.watch_tree = tree;
                            changed = true;
                        }
                    }
                    None => {
                        if self.watch_root.take().is_some() {
                            self.watch_tree.clear();
                            changed = true;
                        }
                    }
                }
                if manifest_sig != self.watch_manifest_sig {
                    self.watch_manifest_sig = manifest_sig;
                    changed = true;
                }
                self.watch_last_scan = Some(Instant::now());
                if changed {
                    self.watch_pending = Some(Instant::now());
                }
            }
            if let Some(since) = self.watch_pending {
                if since.elapsed() >= Duration::from_millis(350) {
                    self.watch_pending = None;
                    let _ = self.start_local_check(self.auto_fix);
                } else {
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
                return;
            }
            if let Some(last) = self.watch_last_scan {
                let elapsed = last.elapsed();
                if elapsed < interval {
                    ctx.request_repaint_after(interval - elapsed);
                }
            }
        }
    }

    fn run_check(
        cancel: &AtomicBool,
        tx: &Sender<Event>,
        gen: u64,
        refresh: bool,
        auto_update: bool,
        auto_fix: bool,
        local_manifest: Option<Manifest>,
    ) {
        cleanup_legacy_partial();
        let (online, manifest, error): (Option<bool>, Option<Manifest>, Option<String>) =
            if let Some(m) = local_manifest {
                (None, Some(m), None)
            } else {
                let fetched = http::fetch_bytes(&manifest_url(), Some(4 * 1024 * 1024), cancel);
                match fetched {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes).to_string();
                        match parse_manifest(&text) {
                            Ok(m) => (Some(true), Some(m), None),
                            Err(e) => (
                                Some(true),
                                None,
                                Some(format!("Invalid manifest: {}", e)),
                            ),
                        }
                    }
                    Err(e) => {
                        if e == "cancelled" {
                            return;
                        }
                        // Offline: never verify from a disk/cached manifest.
                        (Some(false), None, Some(format!("File host unreachable: {}", e)))
                    }
                }
            };
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let dest_root = match manifest.as_ref() {
            Some(mf) => resolve_install_destination(&mf.destination_path),
            None => exe_dir(),
        };
        let start_error = if manifest.is_none() {
            error
                .clone()
                .or_else(|| Some("No manifest available".to_string()))
        } else {
            error.clone()
        };
        if tx
            .send(Event::CheckStart {
                gen,
                refresh,
                online,
                manifest: manifest.clone(),
                destination_root: dest_root.clone(),
                error: start_error,
            })
            .is_err()
        {
            return;
        }
        let Some(mf) = manifest else {
            let _ = tx.send(Event::CheckDone {
                gen,
                refresh,
                online,
                error: error.or_else(|| Some("No manifest available".to_string())),
                auto_update,
                auto_fix,
            });
            return;
        };
        for f in &mf.files {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let Some(rel) = safe_relative(&f.path) else {
                continue;
            };
            let local_path = dest_root.join(&rel);
            let status = classify_file(&local_path, f, &mf.payload_hashes);
            if status == EntryStatus::Verified {
                if let (Some(parent), Some(file_name)) = (
                    local_path.parent(),
                    local_path.file_name().and_then(|n| n.to_str()),
                ) {
                    cleanup_part_files(parent, file_name);
                    cleanup_temp_archives(parent, file_name);
                }
            }
            let entry = Entry {
                display_name: display_file_name(&f.path, &f.name),
                display_folder: display_relative_folder(&f.path),
                manifest: f.clone(),
                status,
                local_path,
            };
            if tx.send(Event::CheckEntry { gen, entry }).is_err() {
                return;
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let _ = tx.send(Event::CheckDone {
            gen,
            refresh,
            online,
            error,
            auto_update,
            auto_fix,
        });
    }

    fn format_speed(bps: f64) -> String {
        if !bps.is_finite() || bps <= 0.0 {
            return "0 B/s".to_string();
        }
        const KB: f64 = 1024.0;
        const MB: f64 = 1024.0 * 1024.0;
        const GB: f64 = 1024.0 * 1024.0 * 1024.0;
        if bps >= GB {
            format!("{:.2} GB/s", bps / GB)
        } else if bps >= MB {
            format!("{:.1} MB/s", bps / MB)
        } else if bps >= KB {
            format!("{:.1} KB/s", bps / KB)
        } else {
            format!("{:.0} B/s", bps)
        }
    }

    fn format_eta(secs: f64) -> String {
        if !secs.is_finite() || secs <= 0.0 {
            return "0s".to_string();
        }
        let s = secs as u64;
        if s >= 3600 {
            format!("{}h {}m", s / 3600, (s % 3600) / 60)
        } else if s >= 60 {
            format!("{}m {}s", s / 60, s % 60)
        } else {
            format!("{}s", s)
        }
    }

    fn failure_status(previous: EntryStatus, message: &str) -> EntryStatus {
        let m = message.to_ascii_lowercase();
        if m.contains("mismatch")
            || m.contains("signature")
            || m.contains("verification")
            || m.contains("extracted file")
        {
            EntryStatus::Invalid
        } else {
            previous
        }
    }

    fn emit_row(tx: &Sender<Event>, gen: u64, index: usize, label: &str, fraction: f32) {
        let _ = tx.send(Event::Row {
            gen,
            index,
            update: RowState::Active {
                label: label.to_string(),
                fraction: fraction.clamp(0.0, 1.0),
                bytes_done: None,
            },
        });
    }

    fn emit_row_bytes(
        tx: &Sender<Event>,
        gen: u64,
        index: usize,
        label: &str,
        fraction: f32,
        bytes_done: u64,
    ) {
        let _ = tx.send(Event::Row {
            gen,
            index,
            update: RowState::Active {
                label: label.to_string(),
                fraction: fraction.clamp(0.0, 1.0),
                bytes_done: Some(bytes_done),
            },
        });
    }

    fn run_sync(
        targets: Vec<SyncTarget>,
        cancel: Arc<AtomicBool>,
        tx: Sender<Event>,
        gen: u64,
        counter: Arc<AtomicU64>,
    ) {
        let count = targets.len();
        if count == 0 {
            return;
        }
        let seven = find_7z_exe();
        let targets = Arc::new(targets);
        let next = Arc::new(AtomicUsize::new(0));
        let workers = count.min(6).max(1);
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            let targets = targets.clone();
            let next = next.clone();
            let cancel = cancel.clone();
            let seven = seven.clone();
            let tx = tx.clone();
            let counter = counter.clone();
            handles.push(thread::spawn(move || loop {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let pos = next.fetch_add(1, Ordering::Relaxed);
                if pos >= targets.len() {
                    break;
                }
                let target = &targets[pos];
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                match sync_one(
                    target,
                    seven.as_deref(),
                    cancel.clone(),
                    tx.clone(),
                    gen,
                    counter.clone(),
                ) {
                    Ok(()) => {
                        let _ = tx.send(Event::Row {
                            gen,
                            index: target.index,
                            update: RowState::Done {
                                status: EntryStatus::Verified,
                            },
                        });
                    }
                    Err(e) => {
                        if e != "cancelled" && !cancel.load(Ordering::Relaxed) {
                            let status = failure_status(target.status, &e);
                            let _ = tx.send(Event::Row {
                                gen,
                                index: target.index,
                                update: RowState::Failed {
                                    message: e,
                                    status,
                                },
                            });
                        }
                    }
                }
            }));
        }
        for h in handles {
            let _ = h.join();
        }
        let cancelled = cancel.load(Ordering::Relaxed);
        for t in targets.iter() {
            let _ = tx.send(Event::FileFinished {
                gen,
                index: t.index,
                cancelled,
            });
        }
    }

    fn sync_one(
        target: &SyncTarget,
        seven: Option<&Path>,
        cancel: Arc<AtomicBool>,
        tx: Sender<Event>,
        gen: u64,
        counter: Arc<AtomicU64>,
    ) -> Result<(), String> {
        if target.file.file_signed && target.file.signature_ok {
            sync_one_v3(target, seven, cancel, tx, gen, counter)
        } else {
            Err("Legacy unsigned manifest entry: re-upload this file in the file-signed format first".into())
        }
    }

    fn sync_one_v3(
        target: &SyncTarget,
        seven: Option<&Path>,
        cancel: Arc<AtomicBool>,
        tx: Sender<Event>,
        gen: u64,
        counter: Arc<AtomicU64>,
    ) -> Result<(), String> {
        let mf = &target.file;
        if !mf.signature_ok {
            return Err("Signature verification failed".into());
        }
        let idx = target.index;
        let Some(parent) = target.local_path.parent() else {
            return Err("Invalid destination path".into());
        };
        let file_name = target
            .local_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(mf.name.as_str())
            .to_string();
        fs::create_dir_all(parent).map_err(|e| format!("create destination: {}", e))?;
        let combined_7z = combined_container_path(parent, &file_name);
        let backup = backup_path(parent, &file_name);
        let expected = mf.archive_size;
        if expected == 0 {
            return Err("Invalid archive size".into());
        }
        // A file is already installed only if its own signed footer verifies
        // locally against the embedded certificate (inner or outer form).
        if target.local_path.exists() {
            let installed_ok = if mf.file_signed {
                verify_inner_file(&target.local_path, mf).is_ok()
                    || verify_outer_file_container(&target.local_path, mf).is_ok()
            } else {
                false
            };
            if installed_ok {
                cleanup_part_files(parent, &file_name);
                cleanup_temp_archives(parent, &file_name);
                return Ok(());
            }
        }
        {
            let chunk_size =
                ((expected + PARTS_PER_FILE as u64 - 1) / PARTS_PER_FILE as u64).max(1);
            let mut parts: Vec<(usize, PathBuf, u64, u64, u64)> = Vec::new();
            let mut existing_total = 0_u64;
            for c in 0..PARTS_PER_FILE {
                let start = c as u64 * chunk_size;
                if start >= expected {
                    break;
                }
                let end = (start + chunk_size).min(expected) - 1;
                let want = end - start + 1;
                let part_no = c + 1;
                let path = part_path(parent, &file_name, part_no);
                let mut have = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                if have > want {
                    if let Ok(f) = OpenOptions::new().write(true).open(&path) {
                        let _ = f.set_len(want);
                    }
                    have = fs::metadata(&path)
                        .map(|m| m.len())
                        .unwrap_or(0)
                        .min(want);
                }
                existing_total += have;
                parts.push((part_no, path, start, end, have));
            }
            for part_no in (parts.len() + 1)..=PARTS_PER_FILE {
                let _ = fs::remove_file(part_path(parent, &file_name, part_no));
            }
            let initial_frac = (existing_total as f32 / expected as f32).clamp(0.0, 1.0);
            emit_row_bytes(
                &tx,
                gen,
                idx,
                &format!("Downloading {}%", (initial_frac * 100.0).round() as i32),
                initial_frac * 0.82,
                existing_total,
            );

            if existing_total < expected {
                let done_atomic = Arc::new(AtomicU64::new(existing_total));
                let stop = Arc::new(AtomicBool::new(false));
                let mut handles = Vec::new();
                for (part_no, part_path, start, end, have) in parts.iter().cloned() {
                    let want = end.saturating_sub(start).saturating_add(1);
                    if have >= want {
                        continue;
                    }
                    let url = mf.url.clone();
                    let cancel = cancel.clone();
                    let stop_check = stop.clone();
                    let stop_set = stop.clone();
                    let done_atomic = done_atomic.clone();
                    let tx = tx.clone();
                    let counter = counter.clone();
                    handles.push(thread::spawn(move || -> Result<(), String> {
                        let remaining = want - have;
                        let start_abs = start + have;
                        let mut file = OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(&part_path)
                            .map_err(|e| format!("open part {}: {}", part_no, e))?;
                        let mut last_emit = Instant::now();
                        let res = http::get_stream_range(
                            &url,
                            start_abs,
                            end,
                            &cancel,
                            Some(remaining),
                            |chunk| {
                                if stop_check.load(Ordering::Relaxed) {
                                    return Err("stopped".into());
                                }
                                file.write_all(chunk)
                                    .map_err(|e| format!("write part {}: {}", part_no, e))?;
                                let done_now = done_atomic
                                    .fetch_add(chunk.len() as u64, Ordering::Relaxed)
                                    + chunk.len() as u64;
                                counter.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                                if last_emit.elapsed() >= Duration::from_millis(120) {
                                    last_emit = Instant::now();
                                    let frac =
                                        (done_now as f32 / expected as f32).clamp(0.0, 1.0);
                                    let label = format!(
                                        "Downloading {}%",
                                        (frac * 100.0).round() as i32
                                    );
                                    emit_row_bytes(
                                        &tx,
                                        gen,
                                        idx,
                                        &label,
                                        frac * 0.82,
                                        done_now,
                                    );
                                }
                                Ok(())
                            },
                        );
                        drop(file);
                        if res.is_err() {
                            stop_set.store(true, Ordering::Relaxed);
                        }
                        match res {
                            Ok(n) if n == remaining => Ok(()),
                            Ok(n) => Err(format!(
                                "Part {} size mismatch ({} / {})",
                                part_no,
                                have + n,
                                want
                            )),
                            Err(e) => Err(e),
                        }
                    }));
                }
                let mut part_err: Option<String> = None;
                for h in handles {
                    match h.join() {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            stop.store(true, Ordering::Relaxed);
                            if e != "stopped" && e != "cancelled" && part_err.is_none() {
                                part_err = Some(e);
                            }
                        }
                        Err(_) => {
                            stop.store(true, Ordering::Relaxed);
                            if part_err.is_none() {
                                part_err = Some("download thread panicked".into());
                            }
                        }
                    }
                }
                if cancel.load(Ordering::Relaxed) {
                    // Keep completed part bytes in the destination folder so
                    // the next attempt resumes from them.
                    return Err("cancelled".into());
                }
                if let Some(e) = part_err {
                    // Network / interruption errors keep the parts for resume.
                    return Err(e);
                }
            }

            for (part_no, path, start, end, _) in &parts {
                let want = (*end).saturating_sub(*start).saturating_add(1);
                let have = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                if have != want {
                    return Err(format!(
                        "Part {} size mismatch ({} / {})",
                        part_no, have, want
                    ));
                }
            }
            emit_row(&tx, gen, idx, "Downloading 100%", 0.82);

            emit_row(&tx, gen, idx, "Combining parts...", 0.84);
            let _ = fs::remove_file(&combined_7z);
            let mut last_combine_err = String::new();
            let mut combined = false;
            for attempt in 0..4 {
                if attempt > 0 {
                    thread::sleep(Duration::from_millis(150));
                }
                let combine_res = (|| -> Result<(), String> {
                    let mut out = OpenOptions::new()
                        .create(true)
                        .write(true)
                        .truncate(true)
                        .open(&combined_7z)
                        .map_err(|e| format!("create combined container: {}", e))?;
                    for (_, path, _, _, _) in &parts {
                        if cancel.load(Ordering::Relaxed) {
                            return Err("cancelled".into());
                        }
                        let mut f = File::open(path)
                            .map_err(|e| format!("open part {}: {}", path.display(), e))?;
                        std::io::copy(&mut f, &mut out)
                            .map_err(|e| format!("combine parts: {}", e))?;
                    }
                    out.flush()
                        .map_err(|e| format!("flush combined container: {}", e))?;
                    let _ = out.sync_all();
                    Ok(())
                })();
                match combine_res {
                    Ok(()) => {
                        combined = true;
                        break;
                    }
                    Err(e) => {
                        if e == "cancelled" || cancel.load(Ordering::Relaxed) {
                            let _ = fs::remove_file(&combined_7z);
                            return Err("cancelled".into());
                        }
                        last_combine_err = e;
                    }
                }
            }
            if !combined {
                let _ = fs::remove_file(&combined_7z);
                if last_combine_err.is_empty() {
                    last_combine_err = "combine parts failed".into();
                }
                return Err(last_combine_err);
            }
            if cancel.load(Ordering::Relaxed) {
                let _ = fs::remove_file(&combined_7z);
                return Err("cancelled".into());
            }
            let actual_size = fs::metadata(&combined_7z)
                .map(|m| m.len())
                .unwrap_or(0);
            if actual_size != expected {
                let _ = fs::remove_file(&combined_7z);
                cleanup_part_files(parent, &file_name);
                return Err(format!(
                    "Archive size mismatch ({} / {})",
                    actual_size, expected
                ));
            }

            // Verify the compressed container's signed footer, both RSA
            // signatures and signed metadata/version BEFORE touching the
            // installed file or extracting anything.
            emit_row(&tx, gen, idx, "Verifying archive...", 0.86);
            let outer_verify = if mf.file_signed {
                verify_outer_file_container(&combined_7z, mf)
            } else {
                verify_outer_container(&combined_7z, mf)
            };
            let core_size = match outer_verify {
                Ok(core) => core,
                Err(e) => {
                    let _ = fs::remove_file(&combined_7z);
                    cleanup_part_files(parent, &file_name);
                    return Err(format!("Archive signature verification failed: {}", e));
                }
            };
            if let Err(e) = (|| -> Result<(), String> {
                let f = OpenOptions::new()
                    .write(true)
                    .open(&combined_7z)
                    .map_err(|e| format!("open combined container: {}", e))?;
                f.set_len(core_size)
                    .map_err(|e| format!("strip outer footer: {}", e))?;
                Ok(())
            })() {
                let _ = fs::remove_file(&combined_7z);
                cleanup_part_files(parent, &file_name);
                return Err(format!("Prepare archive failed: {}", e));
            }

            // The outer signature is verified. Move the previous file to
            // <file>.bak before extraction; the backup is kept after success.
            let mut moved_old = false;
            if target.local_path.exists() {
                let _ = kill_processes_using(&target.local_path);
                if backup.exists() {
                    let _ = kill_processes_using(&backup);
                    let _ = fs::remove_file(&backup);
                }
                let mut move_err: Option<String> = None;
                for attempt in 0..4 {
                    if attempt > 0 {
                        let _ = kill_processes_using(&target.local_path);
                        thread::sleep(Duration::from_millis(180));
                    }
                    match fs::rename(&target.local_path, &backup) {
                        Ok(()) => {
                            mark_backup_created(&backup);
                            move_err = None;
                            moved_old = true;
                            break;
                        }
                        Err(e) => move_err = Some(e.to_string()),
                    }
                }
                if let Some(e) = move_err {
                    let _ = fs::remove_file(&combined_7z);
                    return Err(format!("Backup old file failed: {}", e));
                }
            }

            emit_row(&tx, gen, idx, "Extracting...", 0.90);
            let extract_res =
                extract_into_destination(seven, &combined_7z, &target.local_path, &mf.name);
            let _ = fs::remove_file(&combined_7z);
            match extract_res {
                Ok(()) => {
                    emit_row(&tx, gen, idx, "Verifying file...", 0.94);
                    let verify_res = if mf.file_signed {
                        verify_inner_file(&target.local_path, mf)
                    } else {
                        verify_and_strip_inner(&target.local_path, mf)
                    };
                    match verify_res {
                        Ok(inner_signature) => {
                            cleanup_part_files(parent, &file_name);
                            cleanup_temp_archives(parent, &file_name);
                            emit_row(&tx, gen, idx, "Installing...", 0.98);
                            meta_put_v3(&mf.path, &mf.version, &inner_signature);
                            Ok(())
                        }
                        Err(e) => {
                            let _ = fs::remove_file(&target.local_path);
                            if moved_old {
                                restore_backup(&backup, &target.local_path);
                            }
                            cleanup_part_files(parent, &file_name);
                            cleanup_temp_archives(parent, &file_name);
                            Err(format!("Extracted file verification failed: {}", e))
                        }
                    }
                }
                Err(e) => {
                    let _ = fs::remove_file(&combined_7z);
                    let _ = fs::remove_file(&target.local_path);
                    if moved_old {
                        restore_backup(&backup, &target.local_path);
                    }
                    if e == "cancelled" || cancel.load(Ordering::Relaxed) {
                        return Err("cancelled".into());
                    }
                    cleanup_part_files(parent, &file_name);
                    cleanup_temp_archives(parent, &file_name);
                    Err(e)
                }
            }
        }
    }

    #[allow(dead_code)]
    fn sync_one_v2(
        target: &SyncTarget,
        seven: Option<&Path>,
        cancel: Arc<AtomicBool>,
        tx: Sender<Event>,
        gen: u64,
        counter: Arc<AtomicU64>,
    ) -> Result<(), String> {
        let mf = &target.file;
        if !mf.signature_ok {
            return Err("Signature verification failed".into());
        }
        let idx = target.index;
        let Some(parent) = target.local_path.parent() else {
            return Err("Invalid destination path".into());
        };
        let file_name = target
            .local_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(mf.name.as_str())
            .to_string();
        fs::create_dir_all(parent).map_err(|e| format!("create destination: {}", e))?;
        let archive_7z = archive_7z_path(parent, &file_name);

        if file_matches_manifest(&target.local_path, mf) {
            cleanup_part_files(parent, &file_name);
            cleanup_temp_archives(parent, &file_name);
            meta_put(&mf.path, mf.modified_at, &mf.sha256);
            return Ok(());
        }

        let expected = mf.archive_size;
        if expected > 0 {
            let chunk_size =
                ((expected + PARTS_PER_FILE as u64 - 1) / PARTS_PER_FILE as u64).max(1);
            let mut parts: Vec<(usize, PathBuf, u64, u64, u64)> = Vec::new();
            let mut existing_total = 0_u64;
            for c in 0..PARTS_PER_FILE {
                let start = c as u64 * chunk_size;
                if start >= expected {
                    break;
                }
                let end = (start + chunk_size).min(expected) - 1;
                let want = end - start + 1;
                let part_no = c + 1;
                let path = part_path(parent, &file_name, part_no);
                let mut have = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                if have > want {
                    if let Ok(f) = OpenOptions::new().write(true).open(&path) {
                        let _ = f.set_len(want);
                    }
                    have = fs::metadata(&path)
                        .map(|m| m.len())
                        .unwrap_or(0)
                        .min(want);
                }
                existing_total += have;
                parts.push((part_no, path, start, end, have));
            }
            for part_no in (parts.len() + 1)..=PARTS_PER_FILE {
                let _ = fs::remove_file(part_path(parent, &file_name, part_no));
            }
            let initial_frac = (existing_total as f32 / expected as f32).clamp(0.0, 1.0);
            emit_row_bytes(
                &tx,
                gen,
                idx,
                &format!("Downloading {}%", (initial_frac * 100.0).round() as i32),
                initial_frac * 0.82,
                existing_total,
            );

            if existing_total < expected {
                let done_atomic = Arc::new(AtomicU64::new(existing_total));
                let stop = Arc::new(AtomicBool::new(false));
                let mut handles = Vec::new();
                for (part_no, part_path, start, end, have) in parts.iter().cloned() {
                    let want = end.saturating_sub(start).saturating_add(1);
                    if have >= want {
                        continue;
                    }
                    let url = mf.url.clone();
                    let cancel = cancel.clone();
                    let stop_check = stop.clone();
                    let stop_set = stop.clone();
                    let done_atomic = done_atomic.clone();
                    let tx = tx.clone();
                    let counter = counter.clone();
                    handles.push(thread::spawn(move || -> Result<(), String> {
                        let remaining = want - have;
                        let start_abs = start + have;
                        let mut file = OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(&part_path)
                            .map_err(|e| format!("open part {}: {}", part_no, e))?;
                        let mut last_emit = Instant::now();
                        let res = http::get_stream_range(
                            &url,
                            start_abs,
                            end,
                            &cancel,
                            Some(remaining),
                            |chunk| {
                                if stop_check.load(Ordering::Relaxed) {
                                    return Err("stopped".into());
                                }
                                file.write_all(chunk)
                                    .map_err(|e| format!("write part {}: {}", part_no, e))?;
                                let done_now = done_atomic
                                    .fetch_add(chunk.len() as u64, Ordering::Relaxed)
                                    + chunk.len() as u64;
                                counter.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                                if last_emit.elapsed() >= Duration::from_millis(120) {
                                    last_emit = Instant::now();
                                    let frac =
                                        (done_now as f32 / expected as f32).clamp(0.0, 1.0);
                                    let label = format!(
                                        "Downloading {}%",
                                        (frac * 100.0).round() as i32
                                    );
                                    emit_row_bytes(
                                        &tx,
                                        gen,
                                        idx,
                                        &label,
                                        frac * 0.82,
                                        done_now,
                                    );
                                }
                                Ok(())
                            },
                        );
                        drop(file);
                        if res.is_err() {
                            stop_set.store(true, Ordering::Relaxed);
                        }
                        match res {
                            Ok(n) if n == remaining => Ok(()),
                            Ok(n) => Err(format!(
                                "Part {} size mismatch ({} / {})",
                                part_no,
                                have + n,
                                want
                            )),
                            Err(e) => Err(e),
                        }
                    }));
                }
                let mut part_err: Option<String> = None;
                for h in handles {
                    match h.join() {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            stop.store(true, Ordering::Relaxed);
                            if e != "stopped" && e != "cancelled" && part_err.is_none() {
                                part_err = Some(e);
                            }
                        }
                        Err(_) => {
                            stop.store(true, Ordering::Relaxed);
                            if part_err.is_none() {
                                part_err = Some("download thread panicked".into());
                            }
                        }
                    }
                }
                if cancel.load(Ordering::Relaxed) {
                    // Keep completed part bytes in the destination folder so
                    // the next attempt resumes from them.
                    return Err("cancelled".into());
                }
                if let Some(e) = part_err {
                    // Network / interruption errors keep the parts for resume.
                    return Err(e);
                }
            }

            for (part_no, path, start, end, _) in &parts {
                let want = (*end).saturating_sub(*start).saturating_add(1);
                let have = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                if have != want {
                    return Err(format!(
                        "Part {} size mismatch ({} / {})",
                        part_no, have, want
                    ));
                }
            }
            emit_row(&tx, gen, idx, "Downloading 100%", 0.82);

            emit_row(&tx, gen, idx, "Combining parts...", 0.84);
            let _ = fs::remove_file(&archive_7z);
            let mut last_combine_err = String::new();
            let mut combined = false;
            for attempt in 0..4 {
                let _ = kill_processes_using(&target.local_path);
                if attempt > 0 {
                    thread::sleep(Duration::from_millis(150));
                }
                let combine_res = (|| -> Result<(), String> {
                    let mut out = OpenOptions::new()
                        .create(true)
                        .write(true)
                        .truncate(true)
                        .open(&target.local_path)
                        .map_err(|e| format!("create combined file in destination: {}", e))?;
                    for (_, path, _, _, _) in &parts {
                        if cancel.load(Ordering::Relaxed) {
                            return Err("cancelled".into());
                        }
                        let mut f = File::open(path)
                            .map_err(|e| format!("open part {}: {}", path.display(), e))?;
                        std::io::copy(&mut f, &mut out)
                            .map_err(|e| format!("combine parts: {}", e))?;
                    }
                    out.flush().map_err(|e| format!("flush combined file: {}", e))?;
                    let _ = out.sync_all();
                    Ok(())
                })();
                match combine_res {
                    Ok(()) => {
                        combined = true;
                        break;
                    }
                    Err(e) => {
                        if e == "cancelled" || cancel.load(Ordering::Relaxed) {
                            let _ = fs::remove_file(&target.local_path);
                            return Err("cancelled".into());
                        }
                        last_combine_err = e;
                    }
                }
            }
            if !combined {
                if last_combine_err.is_empty() {
                    last_combine_err = "combine parts failed".into();
                }
                return Err(last_combine_err);
            }
            if cancel.load(Ordering::Relaxed) {
                let _ = fs::remove_file(&target.local_path);
                return Err("cancelled".into());
            }
            let actual_size = fs::metadata(&target.local_path)
                .map(|m| m.len())
                .unwrap_or(0);
            if actual_size != expected {
                let _ = fs::remove_file(&target.local_path);
                cleanup_part_files(parent, &file_name);
                return Err(format!(
                    "Archive size mismatch ({} / {})",
                    actual_size, expected
                ));
            }
            if !mf.archive_sha256.is_empty() {
                emit_row(&tx, gen, idx, "Verifying archive...", 0.86);
                let (_, hash) = sha256_file(&target.local_path)?;
                if !hash.eq_ignore_ascii_case(&mf.archive_sha256) {
                    let _ = fs::remove_file(&target.local_path);
                    cleanup_part_files(parent, &file_name);
                    return Err("Archive SHA-256 mismatch".into());
                }
            }
        } else {
            // Unknown archive size: fall back to a direct stream download into
            // the destination path as the combined archive.
            let _ = fs::remove_file(&target.local_path);
            let mut file = File::create(&target.local_path)
                .map_err(|e| format!("create archive in destination: {}", e))?;
            let mut done = 0_u64;
            let mut last_emit = Instant::now();
            let res = http::get_stream(&mf.url, &cancel, None, |chunk| {
                file.write_all(chunk)
                    .map_err(|e| format!("write archive: {}", e))?;
                counter.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                done += chunk.len() as u64;
                if last_emit.elapsed() >= Duration::from_millis(120) {
                    last_emit = Instant::now();
                    let label = format!("Downloading {} KB", done / 1024);
                    emit_row_bytes(&tx, gen, idx, &label, 0.45, done);
                }
                Ok(())
            });
            drop(file);
            if let Err(e) = res {
                let _ = fs::remove_file(&target.local_path);
                if cancel.load(Ordering::Relaxed) || e == "cancelled" {
                    return Err("cancelled".into());
                }
                return Err(e);
            }
            emit_row(&tx, gen, idx, "Downloading 100%", 0.82);
            if !mf.archive_sha256.is_empty() {
                emit_row(&tx, gen, idx, "Verifying archive...", 0.86);
                let (_, hash) = sha256_file(&target.local_path)?;
                if !hash.eq_ignore_ascii_case(&mf.archive_sha256) {
                    let _ = fs::remove_file(&target.local_path);
                    return Err("Archive SHA-256 mismatch".into());
                }
            }
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = fs::remove_file(&target.local_path);
            return Err("cancelled".into());
        }

        // The combined archive is temporarily stored at the destination path;
        // rename it to `<file>.7z` so 7-Zip can decompress it back into the
        // final `<file>` without colliding with its own open archive.
        let _ = fs::remove_file(&archive_7z);
        if let Err(e) = fs::rename(&target.local_path, &archive_7z) {
            let _ = fs::remove_file(&archive_7z);
            return Err(format!("prepare extraction: {}", e));
        }
        emit_row(&tx, gen, idx, "Extracting...", 0.90);
        let extract_res =
            extract_into_destination(seven, &archive_7z, &target.local_path, &mf.name);
        let _ = fs::remove_file(&archive_7z);
        match extract_res {
            Ok(()) => {
                emit_row(&tx, gen, idx, "Verifying file...", 0.94);
                let verify_res = (|| -> Result<(), String> {
                    let meta = fs::metadata(&target.local_path)
                        .map_err(|e| format!("extracted file: {}", e))?;
                    if meta.len() != mf.size {
                        return Err(format!(
                            "Extracted size mismatch ({} / {})",
                            meta.len(),
                            mf.size
                        ));
                    }
                    if !mf.sha256.is_empty() {
                        let (_, hash) = sha256_file(&target.local_path)?;
                        if !hash.eq_ignore_ascii_case(&mf.sha256) {
                            return Err("Extracted SHA-256 mismatch".into());
                        }
                    }
                    if !file_matches_manifest(&target.local_path, mf) {
                        return Err("Installed file verification failed".into());
                    }
                    Ok(())
                })();
                cleanup_part_files(parent, &file_name);
                cleanup_temp_archives(parent, &file_name);
                match verify_res {
                    Ok(()) => {
                        emit_row(&tx, gen, idx, "Installing...", 0.98);
                        meta_put(&mf.path, mf.modified_at, &mf.sha256);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Err(e) => {
                // The combined archive was removed; keep completed parts only
                // when cancelled so the next attempt can re-combine them.
                if e == "cancelled" || cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                cleanup_part_files(parent, &file_name);
                cleanup_temp_archives(parent, &file_name);
                Err(e)
            }
        }
    }
}
// ---------------------------------------------------------------------------
// Single instance — a second launch focuses the already-open window instead
// of creating another one. Checked BEFORE elevation so a second click never
// even shows the UAC prompt while the app is already running.
// ---------------------------------------------------------------------------
mod single {
    use std::ffi::c_void;

    const MUTEX_NAME: &str = "Local\\DSA-Next-SingleInstance";
    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const SW_RESTORE: i32 = 9;
    const SW_SHOW: i32 = 5;

    #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const c_void, owner: i32, name: *const u16) -> *mut c_void;
        fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn GetLastError() -> u32;
        fn GetCurrentThreadId() -> u32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn IsIconic(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
        fn BringWindowToTop(hwnd: *mut c_void) -> i32;
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn AttachThreadInput(attach: u32, attach_to: u32, on: i32) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn find_window() -> *mut c_void {
        let title = wide(crate::APP_NAME);
        unsafe {
            let h = FindWindowW(std::ptr::null(), title.as_ptr());
            if h.is_null() || IsWindowVisible(h) == 0 {
                std::ptr::null_mut()
            } else {
                h
            }
        }
    }

    fn focus(hwnd: *mut c_void) {
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            let cur = GetCurrentThreadId();
            let fg = GetForegroundWindow();
            let fg_tid = if fg.is_null() {
                0
            } else {
                GetWindowThreadProcessId(fg, std::ptr::null_mut())
            };
            let tgt_tid = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
            let a_fg = fg_tid != 0 && fg_tid != cur && AttachThreadInput(cur, fg_tid, 1) != 0;
            let a_tgt = tgt_tid != 0 && tgt_tid != cur && AttachThreadInput(cur, tgt_tid, 1) != 0;
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
            if a_tgt {
                AttachThreadInput(cur, tgt_tid, 0);
            }
            if a_fg {
                AttachThreadInput(cur, fg_tid, 0);
            }
        }
    }

    /// Called first in `main()`: if a running instance's window exists (or is
    /// still coming up), focus it and let `main()` exit before elevation.
    pub fn focus_existing() -> bool {
        let mut hwnd = find_window();
        if hwnd.is_null() {
            // No window yet: only wait if another instance already holds the
            // single-instance mutex (it may be finishing startup / UAC).
            let name = wide(MUTEX_NAME);
            let probe = unsafe { OpenMutexW(SYNCHRONIZE, 0, name.as_ptr()) };
            if probe.is_null() {
                return false;
            }
            unsafe {
                CloseHandle(probe);
            }
            for _ in 0..60 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                hwnd = find_window();
                if !hwnd.is_null() {
                    break;
                }
            }
        }
        if hwnd.is_null() {
            return false;
        }
        focus(hwnd);
        true
    }

    /// Called after elevation: the first instance keeps the per-session mutex
    /// open for its whole lifetime. Any later instance waits for the window,
    /// focuses it and returns false so `main()` exits without a second window.
    pub fn acquire_or_focus() -> bool {
        let name = wide(MUTEX_NAME);
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        let exists = unsafe { GetLastError() == ERROR_ALREADY_EXISTS };
        // On success the handle stays open (never closed) until process exit.
        if !exists {
            return true;
        }
        let mut hwnd = find_window();
        for _ in 0..120 {
            if !hwnd.is_null() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            hwnd = find_window();
        }
        if !hwnd.is_null() {
            focus(hwnd);
        }
        if !h.is_null() {
            unsafe {
                CloseHandle(h);
            }
        }
        false
    }
}

// ---------------------------------------------------------------------------
// Privilege elevation — relaunch through the UAC admin prompt when needed.
// ---------------------------------------------------------------------------
mod elevate {
    use std::ffi::c_void;

    #[cfg(target_os = "windows")]
#[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn GetTokenInformation(
            token: *mut c_void,
            class: u32,
            info: *mut c_void,
            len: u32,
            ret_len: *mut u32,
        ) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    #[cfg(target_os = "windows")]
#[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            op: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> *mut c_void;
    }
#[cfg(not(target_os = "windows"))]
#[allow(unused_imports)]
use crate::win32_stub::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn is_elevated() -> bool {
        unsafe {
            let mut token: *mut c_void = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), 0x0008, &mut token) == 0 {
                return false;
            }
            let mut elevated: u32 = 0;
            let mut ret: u32 = 0;
            let ok = GetTokenInformation(
                token,
                20, // TokenElevation
                &mut elevated as *mut u32 as *mut c_void,
                4,
                &mut ret,
            );
            CloseHandle(token);
            ok != 0 && elevated != 0
        }
    }

    /// Normal launch / double-click / terminal start: if not elevated, ask
    /// Windows for the UAC admin prompt via ShellExecuteW "runas" and exit
    /// this unelevated instance so only the elevated copy stays open.
    pub fn ensure_admin() {
        if is_elevated() {
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let params = std::env::args_os()
            .skip(1)
            .map(|a| format!("\"{}\"", a.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" ");
        let op = wide("runas");
        let file = wide(&exe.to_string_lossy());
        let par = wide(&params);
        let r = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                par.as_ptr(),
                std::ptr::null(),
                1,
            )
        };
        if r as isize > 32 {
            std::process::exit(0);
        }
    }
}

/// Preview PNG stored next to a clip (`clip.png`); applied directly when
/// "Wallpaper as Picture" is enabled instead of decoding the video.
fn picture_for(video: &Path) -> Option<PathBuf> {
    let p = video.with_extension("png");
    p.is_file().then_some(p)
}

/// Loads a wallpaper clip BEFORE the window is created. Only spawns the
/// video decoder when the saved settings will actually show video (live
/// video mode, or picture mode with no preview PNG); picture mode and
/// manual backdrop themes open instantly with no decoder running.
fn preload_live_wallpaper(saved: &Persisted) -> (LiveWallpaper, Vec<PathBuf>, usize) {
    let wallpapers = scan_wallpapers();
    let wanted = if saved.live_wallpaper.is_empty() {
        "lanterns-dusk.mp4"
    } else {
        saved.live_wallpaper.as_str()
    };
    let find = |name: &str| {
        wallpapers.iter().position(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
    };
    let idx = find(wanted)
        .or_else(|| find("lanterns-dusk.mp4"))
        .unwrap_or(0);
    let mut live = LiveWallpaper::new();
    if let Some(p) = wallpapers.get(idx) {
        let wants_video = saved.live_on && !(saved.still_image && picture_for(p).is_some());
        if wants_video {
            let tw = WP_TARGET_W.clamp(320, 1600) & !1;
            let th = WP_TARGET_H.clamp(200, 1200) & !1;
            live.set_path(Some(p.clone()), (tw, th));
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(8000) {
                let ready = live
                    .slot
                    .lock()
                    .map(|g| g.seq != live.spawn_seq)
                    .unwrap_or(false);
                if ready {
                    break;
                }
                if live.handle.as_ref().is_some_and(|h| h.is_finished()) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(4));
            }
        }
    }
    (live, wallpapers, idx)
}

// ---------------------------------------------------------------------------
// DSA Next Installer behaviour for DsaSettings.exe.
//
// The single downloaded EXE is both the settings window and the installer.
// When launched from anywhere other than <InstallDir>\settings\DsaSettings.exe
// it elevates, copies itself into the install folder, creates Desktop /
// Start Menu shortcuts and relaunches the installed copy. A complete install
// folder opens the settings UI; an install folder with missing payload files
// stays on the "DSA Next Installer" tab and uses the signed file host to
// install them.
// ---------------------------------------------------------------------------
mod self_install {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    pub fn default_install_dir() -> PathBuf {
        if let Some(dir) = super::dsa_state::get("InstallDir") {
            let dir = dir.trim();
            if !dir.is_empty() {
                let p = PathBuf::from(dir);
                if p.is_absolute() {
                    return p;
                }
            }
        }
        #[cfg(target_os = "windows")]
        {
            PathBuf::from(r"C:\Program Files\DSA Next")
        }
        #[cfg(not(target_os = "windows"))]
        {
            super::dsa_state::home_dir()
        }
    }

    fn installed_exe(install_dir: &Path) -> PathBuf {
        install_dir.join("settings").join("DsaSettings.exe")
    }

    fn same_path(a: &Path, b: &Path) -> bool {
        match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            (Ok(x), Ok(y)) => x == y,
            _ => a
                .to_string_lossy()
                .eq_ignore_ascii_case(&b.to_string_lossy()),
        }
    }

    /// True when this process is the copy stored in the install folder.
    pub fn is_running_installed() -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let dir = default_install_dir();
        same_path(&exe, &installed_exe(&dir))
    }

    fn ensure_state(install_dir: &Path) {
        let dir = install_dir.to_string_lossy().into_owned();
        let cur_i = super::dsa_state::get("InstallDir").unwrap_or_default();
        let cur_d = super::dsa_state::get("DownloadDir").unwrap_or_default();
        if cur_i.trim().is_empty() || cur_d.trim().is_empty() {
            let pairs = [
                ("InstallDir", dir.as_str()),
                ("DownloadDir", dir.as_str()),
            ];
            let _ = super::dsa_state::set_many(&pairs);
        }
    }

    /// Pin this process to the single install folder and make sure the JSON
    /// state file carries the default InstallDir / DownloadDir keys.
    pub fn pin_home() {
        let dir = default_install_dir();
        super::dsa_state::set_home_override(dir.clone());
        ensure_state(&dir);
    }

    fn create_shortcuts(install_dir: &Path) {
        let target = installed_exe(install_dir);
        let icon = install_dir.join("assets").join("icon-exe.ico");
        let icon_src = if icon.is_file() {
            icon.to_string_lossy().into_owned()
        } else {
            target.to_string_lossy().into_owned()
        };
        let ps = r#"$ErrorActionPreference = 'SilentlyContinue'
$target = $env:DSA_NEXT_LNK_TARGET
$icon = $env:DSA_NEXT_LNK_ICON
$work = $env:DSA_NEXT_LNK_WORK
$ws = New-Object -ComObject WScript.Shell
$dirs = @([Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs'))
foreach ($d in $dirs) {
  if (-not $d) { continue }
  $lnk = Join-Path $d 'DSA Next.lnk'
  $s = $ws.CreateShortcut($lnk)
  $s.TargetPath = $target
  $s.WorkingDirectory = $work
  $s.IconLocation = ($icon + ',0')
  $s.Description = 'DSA Next'
  $s.Save()
}"#;
        let mut cmd = Command::new("powershell.exe");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            ps,
        ]);
        cmd.env("DSA_NEXT_LNK_TARGET", target.to_string_lossy().to_string())
            .env("DSA_NEXT_LNK_ICON", icon_src)
            .env(
                "DSA_NEXT_LNK_WORK",
                install_dir.to_string_lossy().to_string(),
            );
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let _ = cmd.status();
    }

    /// Copy this EXE into <InstallDir>\settings\DsaSettings.exe, create the
    /// shortcuts and launch the installed copy. Returns true when the
    /// installed copy was started (the caller should exit).
    pub fn install_and_relaunch() -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let install_dir = default_install_dir();
        let dest = installed_exe(&install_dir);
        if same_path(&exe, &dest) {
            return false;
        }
        let Some(parent) = dest.parent() else {
            return false;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
        let mut copied = false;
        let tmp = parent.join("DsaSettings.exe.tmp");
        let _ = std::fs::remove_file(&tmp);
        if std::fs::copy(&exe, &tmp).is_ok() {
            if std::fs::rename(&tmp, &dest).is_ok() {
                copied = true;
            } else if std::fs::copy(&tmp, &dest).is_ok() {
                let _ = std::fs::remove_file(&tmp);
                copied = true;
            } else {
                let _ = std::fs::remove_file(&tmp);
            }
        }
        // An already installed copy may be running and locking dest; keep that
        // copy when present, otherwise try a direct copy as a last resort.
        if !copied && !dest.is_file() {
            copied = std::fs::copy(&exe, &dest).is_ok();
        }
        if !dest.is_file() {
            return false;
        }
        create_shortcuts(&install_dir);
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let mut cmd = Command::new(&dest);
        cmd.args(&args).current_dir(&install_dir);
        match cmd.spawn() {
            Ok(_) => true,
            Err(_) => {
                pin_home();
                false
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    // SCM launch check must be first: when Windows starts the registered
    // background service, run the headless update loop instead of the GUI.
    // A normal launch fails the dispatcher with error 1063 and falls through
    // to the regular original Hive UI below.
    if service::run_if_service() {
        std::process::exit(0);
    }
    // Host-style launches from DSA Next (--page, --app, --stack-with,
    // --uninstall-app, --install-apk) and the DSA_NEXT_TEST environment run
    // as the current user inside this single process: no service
    // registration, no single-instance mutex and no UAC round trip. They
    // speak to dsa.exe via its documented CLI/JSON contract, inside the
    // original Hive UI shell.
    let host_mode = dsa_ui::has_start_args() || std::env::var_os("DSA_NEXT_TEST").is_some();
    if !host_mode {
        // Single instance: if DSA Next is already open, bring its window to the
        // front and exit immediately (no UAC prompt, no second window).
        if single::focus_existing() {
            std::process::exit(0);
        }
        let installed = self_install::is_running_installed();
        // Always run elevated: normal launches trigger the UAC admin prompt.
        elevate::ensure_admin();
        if !installed {
            // Downloaded / moved EXE: install into <InstallDir>\settings,
            // create shortcuts and relaunch the installed copy.
            if self_install::install_and_relaunch() {
                std::process::exit(0);
            }
        }
        // Pin the state directory to the install folder so dsa-next-state.json
        // is read/written in the single Program Files folder.
        self_install::pin_home();
        // After elevation: claim the single-instance mutex; if another elevated
        // copy won the race, focus its window and exit instead of opening again.
        if !single::acquire_or_focus() {
            std::process::exit(0);
        }
        // Tell the background service that the GUI owns the update flow while
        // this instance is open.
        service::mark_gui_running();
        // Register / refresh the DSA Next background service so its ImagePath
        // follows the exe wherever it is currently launched from and keep it
        // running when the GUI closes.
        std::thread::spawn(|| {
            service::ensure_registered();
        });
    }
    // Before any settings decode or window creation: detect whether DSA Next
    // is installed. Installed -> "DSA Next" tab; not installed -> "DSA Next
    // Installer" tab with the intro flow.
    let wsa_installed = wsa_check::is_installed();
    // Restore all saved settings from HKCU\Software\DSA Next before decoding.
    let saved = persist::load();
    // Decode the saved wallpaper first when it is video; otherwise open fast.
    let preload = preload_live_wallpaper(&saved);
    // Window + taskbar icon comes straight from the shared runtime assets
    // (never embedded downstream of the EXEs); the EXE resource is fallback.
    // Frameless transparent viewport with tight 720×480 bounds: rounded Tahoe
    // corners without reserving invisible shadow padding around the window.
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WIN_W, WIN_H])
        .with_min_inner_size([WIN_W, WIN_H])
        .with_max_inner_size([WIN_W, WIN_H])
        .with_resizable(false)
        .with_title(APP_NAME)
        .with_decorations(false)
        .with_transparent(true);
    if let Some((w, h, rgba)) = load_icon_rgba() {
        viewport = viewport.with_icon(Arc::new(egui::IconData {
            rgba,
            width: w,
            height: h,
        }));
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            Ok(Box::new(HelloApp::new(
                cc,
                preload,
                saved,
                wsa_installed,
            )))
        }),
    )
}
