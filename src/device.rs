use apex_pro_control::*;
use hidapi::HidApi;
use windows_sys::Win32::{Foundation::*, System::Diagnostics::ToolHelp::*};

pub enum Request {
    Detect,
    Firmware,
    Feature(Box<[u8; 643]>),
    Restore,
}
fn conflicts() -> Result<(), String> {
    // SAFETY: ToolHelp writes into a correctly sized local entry. Always close the snapshot.
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return Err("Cannot check for other lighting apps.".into());
        }
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(h, &mut e);
        if more == 0 {
            CloseHandle(h);
            return Err("Process list unavailable.".into());
        }
        while more != 0 {
            let name = String::from_utf16_lossy(
                &e.szExeFile[..e
                    .szExeFile
                    .iter()
                    .position(|v| *v == 0)
                    .unwrap_or(e.szExeFile.len())],
            );
            if [
                "steelseriesengine.exe",
                "steelseriesprism.exe",
                "steelseriesgg.exe",
                "openrgb.exe",
                "signalrgb.exe",
                "perihub.exe",
                "rgbctrl.exe",
                "ssgg.exe",
                "omniled.exe",
            ]
            .contains(&name.to_ascii_lowercase().as_str())
            {
                CloseHandle(h);
                return Err(format!("Close {name} before applying changes."));
            }
            more = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
    }
    Ok(())
}
pub fn run(action: Request) -> Result<String, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;

    let mut found = api.device_list().filter(|d| {
        matches_board(
            d.vendor_id(),
            d.product_id(),
            d.usage_page(),
            d.usage(),
            &d.path().to_string_lossy(),
        )
    });
    let info = found
        .next()
        .ok_or("Offline preview • Connect the full-size 2019 Apex Pro and refresh.")?;
    if found.next().is_some() {
        return Err("Connect only one Apex Pro at a time.".into());
    }
    if matches!(action, Request::Detect) {
        return Ok(format!(
            "Apex Pro detected   /   {}",
            conflicts()
                .err()
                .unwrap_or_else(|| "Ready for temporary changes".into())
        ));
    }
    conflicts()?;
    let device = info
        .open_device(&api)
        .map_err(|_| "Cannot open the keyboard. Close other controllers and refresh.")?;
    match action {
        Request::Detect => unreachable!(),
        Request::Firmware => {
            let read = |led| -> Result<String, String> {
                if device
                    .write(&firmware_query(led))
                    .map_err(|_| "Firmware query failed.")?
                    != 65
                {
                    return Err("Incomplete query.".into());
                }
                let mut bytes = [0; 65];
                let n = device
                    .read_timeout(&mut bytes, 600)
                    .map_err(|_| "No firmware response.")?;
                parse_version(&bytes[..n])
                    .map(str::to_owned)
                    .ok_or_else(|| "Firmware version unavailable.".into())
            };
            return Ok(format!(
                "Keyboard firmware {}   /   LED firmware {}",
                read(false)?,
                read(true)?
            ));
        }
        Request::Feature(bytes) => device
            .send_feature_report(&bytes[..])
            .map_err(|_| "Display transfer failed. Check USB and refresh.")?,
        Request::Restore => {
            if device
                .write(&restore())
                .map_err(|_| "Unable to return lighting control.")?
                != 65
            {
                return Err("Incomplete transfer. Check the keyboard.".into());
            }
        }
    }
    Ok("Command sent • Check the keyboard. No profile was saved.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires an attached Apex Pro with GG and other controllers exited"]
    fn physical_display() {
        println!("{}", run(Request::Firmware).unwrap());
        let result = run(Request::Feature(Box::new(rgb(&[0x205070; 256]))));
        std::thread::sleep(std::time::Duration::from_millis(750));
        let released = run(Request::Restore);
        result.unwrap();
        released.unwrap();
    }
}
