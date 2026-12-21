//! O que muda de um sistema para o outro: pasta de dados, nome do computador,
//! hora local, pendrives e ejetar.

use std::path::{Path, PathBuf};

/// Pasta de dados do app. No Windows fica em AppData\Local: o cache de músicas
/// não deve ir para o perfil móvel (Roaming).
pub fn data_dir() -> PathBuf {
    let base = if cfg!(windows) { dirs::data_local_dir() } else { dirs::data_dir() };
    base.unwrap_or_else(|| ".".into()).join("Ilmarfy")
}

/// Pasta de fontes do Windows (o sistema pode não estar em C:)
pub fn windows_font(file: &str) -> PathBuf {
    let root = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    root.join("Fonts").join(file)
}

pub use sys::{eject, hostname, local_hour, removable_drives};

#[cfg(not(windows))]
mod sys {
    use super::*;
    use std::process::Command;

    fn output(cmd: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(cmd).args(args).output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
    }

    pub fn hostname() -> Option<String> {
        output("hostname", &[]).map(|s| s.trim_end_matches(".local").to_string())
    }

    pub fn local_hour() -> Option<u32> {
        output("date", &["+%H"])?.parse().ok()
    }

    /// Pendrives e cartões conectados: (nome, pasta)
    pub fn removable_drives() -> Vec<(String, PathBuf)> {
        let mut out = Vec::new();
        let mut scan = |base: PathBuf| {
            for e in std::fs::read_dir(&base).into_iter().flatten().flatten() {
                let path = e.path();
                // No Mac o disco do sistema aparece em /Volumes como link para "/"
                if std::fs::canonicalize(&path).is_ok_and(|c| c == Path::new("/")) {
                    continue;
                }
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || name == "Recovery" || name.starts_with("com.apple") {
                    continue;
                }
                if path.is_dir() {
                    out.push((name, path));
                }
            }
        };
        if cfg!(target_os = "macos") {
            scan(PathBuf::from("/Volumes"));
        } else {
            let user = std::env::var("USER").unwrap_or_default();
            scan(PathBuf::from(format!("/run/media/{user}")));
            scan(PathBuf::from(format!("/media/{user}")));
        }
        out
    }

    /// Ejeta o pendrive (Mac: diskutil; Linux: gio/udisks)
    pub fn eject(path: &Path) -> Result<(), String> {
        let out = if cfg!(target_os = "macos") {
            Command::new("diskutil").arg("eject").arg(path).output()
        } else {
            Command::new("gio").args(["mount", "-e"]).arg(path).output()
        };
        match out {
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;

    /// Valor de GetDriveTypeW para pendrive/cartão
    const DRIVE_REMOVABLE: u32 = 2;
    /// Não abre uma janela preta de console
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn hostname() -> Option<String> {
        std::env::var("COMPUTERNAME").ok().filter(|s| !s.is_empty())
    }

    pub fn local_hour() -> Option<u32> {
        // SAFETY: SYSTEMTIME só tem inteiros; a chamada apenas a preenche
        let t = unsafe {
            let mut t: SYSTEMTIME = std::mem::zeroed();
            GetLocalTime(&mut t);
            t
        };
        Some(t.wHour.into())
    }

    /// Pendrives e cartões conectados: ("CARRO (E:)", "E:\")
    pub fn removable_drives() -> Vec<(String, PathBuf)> {
        // SAFETY: sem parâmetros
        let mask = unsafe { GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mask & (1 << i) != 0)
            .filter_map(|i| {
                let letter = (b'A' + i) as char;
                let root = format!("{letter}:\\");
                let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
                // SAFETY: `wide` termina em zero
                if unsafe { GetDriveTypeW(wide.as_ptr()) } != DRIVE_REMOVABLE {
                    return None;
                }
                let mut name = [0u16; 261];
                // SAFETY: `name` tem o tamanho informado; os outros campos são opcionais
                let ok = unsafe {
                    GetVolumeInformationW(
                        wide.as_ptr(),
                        name.as_mut_ptr(),
                        name.len() as u32,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        0,
                    )
                };
                // Leitor de cartão vazio: a letra existe, mas não há mídia
                if ok == 0 {
                    return None;
                }
                let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
                let label = String::from_utf16_lossy(&name[..end]);
                let label = if label.is_empty() { "Pendrive".into() } else { label };
                Some((format!("{label} ({letter}:)"), PathBuf::from(root)))
            })
            .collect()
    }

    /// O mesmo "Ejetar" do Explorador de Arquivos. O Windows não devolve o resultado,
    /// então confere se a unidade sumiu.
    pub fn eject(path: &Path) -> Result<(), String> {
        let drive: String = path.to_string_lossy().chars().take(2).collect();
        let valid = matches!(drive.as_bytes(), [l, b':'] if l.is_ascii_alphabetic());
        if !valid {
            return Err("isso não é um pendrive".into());
        }
        let script = format!(
            "(New-Object -ComObject Shell.Application).Namespace(17).ParseName('{drive}').InvokeVerb('Eject'); Start-Sleep -Seconds 2"
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        for _ in 0..10 {
            if !removable_drives().iter().any(|(_, p)| p == path) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Err("o Windows ainda está usando o pendrive. Feche as janelas abertas nele e tente de novo".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn informacoes_do_sistema() {
        assert!(hostname().is_some_and(|h| !h.is_empty()));
        assert!(local_hour().is_some_and(|h| h < 24));
        assert!(data_dir().ends_with("Ilmarfy"));
        // Não pode falhar mesmo sem nenhum pendrive
        println!("{:?}", removable_drives());
    }
}
