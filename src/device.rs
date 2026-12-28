use apex_pro_control::*;
use hidapi::HidApi;
use windows_sys::Win32::{Foundation::*, System::Diagnostics::ToolHelp::*};

pub struct Sweep {
    pub board: [u8; 32],
    pub values: [u16; 256],
}
pub enum Request {
    Detect,
    Hall {
        tx: std::sync::mpsc::SyncSender<Sweep>,
    },
    Playback(std::sync::mpsc::Receiver<Colors>),
    Preview {
        reapply: bool,
        map: Box<preview::Map>,
        baseline: Box<preview::Map>,
        expected_path: Vec<u8>,
        stored: Option<profiles::StoredSlot>,
    },
    Slots,
    Firmware,
    Feature(Box<[u8; 643]>),
    Restore,
}
pub fn identity() -> Result<Vec<u8>, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let mut list = api.device_list().filter(|d| {
        matches_board(
            d.vendor_id(),
            d.product_id(),
            d.usage_page(),
            d.usage(),
            &d.path().to_string_lossy(),
        )
    });
    let device = list.next().ok_or("Connect the original Apex Pro first.")?;
    if list.next().is_some() {
        return Err("Only one keyboard is supported.".into());
    }
    Ok(device.path().to_bytes().to_vec())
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
#[derive(Debug)]
pub enum Reply {
    Reapplied,
    Message(String),
    Slots(Vec<profiles::Summary>),
}
pub fn run(action: Request) -> Result<Reply, String> {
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
        return Ok(Reply::Message(format!(
            "Apex Pro detected   /   {}",
            conflicts()
                .err()
                .unwrap_or_else(|| "Ready for temporary changes".into())
        )));
    }
    let _guard = ControllerGuard::acquire()?;
    conflicts()?;
    let device = info
        .open_device(&api)
        .map_err(|_| "Cannot open the keyboard. Close other controllers and refresh.")?;
    match action {
        Request::Detect => unreachable!(),
        Request::Firmware | Request::Slots | Request::Hall { .. } | Request::Preview { .. } => {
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
            let kbd = read(false)?;
            let leds = read(true)?;
            if let Request::Hall { tx } = action {
                if kbd != "4.16.8" || leds != "4.16.8" {
                    return Err("Hall monitor requires firmware 4.16.8.".into());
                }
                use sha2::{Digest, Sha256};
                let mut key = Sha256::new();
                key.update(b"1038:1610/4.16.8/");
                key.update(info.path().to_bytes());
                key.update(info.serial_number().unwrap_or_default().as_bytes());
                return monitor(&device, key.finalize().into(), tx);
            }
            if let Request::Preview {
                map,
                baseline,
                expected_path,
                stored,
                reapply,
            } = action
            {
                if kbd != "4.16.8" || leds != "4.16.8" || expected_path != info.path().to_bytes() {
                    return Err("Keyboard or firmware changed. Reload the GG snapshot.".into());
                }
                {
                    let slot = stored.ok_or("Read and link the per-key slot first.")?;
                    let verified = profiles::inspect(&mut SlotReader(&device), slot.number)?;
                    if verified.stored != slot || !verified.primary.matches(&baseline) {
                        return Err(
                            "Stored profile changed. No preview sent. Read slots again.".into()
                        );
                    }
                }
                conflicts()?;
                device
                    .send_feature_report(&map.frame())
                    .map_err(|_| TRANSFER_UNCERTAIN)?;
                if reapply {
                    return Ok(Reply::Reapplied);
                }
                return Ok(Reply::Message(
                    "Temporary command sent. Switch behaviour unverified. No profile saved.".into(),
                ));
            }
            if matches!(action, Request::Slots) {
                if kbd != "4.16.8" || leds != "4.16.8" {
                    return Err("Profile reading requires keyboard and LED firmware 4.16.8.".into());
                }
                let mut reader = SlotReader(&device);
                let mut slots = Vec::new();
                for slot in 1..=5 {
                    conflicts()?;
                    slots.push(profiles::inspect(&mut reader, slot)?);
                }
                return Ok(Reply::Slots(slots));
            }
            return Ok(Reply::Message(format!(
                "Keyboard firmware {}   /   LED firmware {}",
                kbd, leds
            )));
        }
        Request::Playback(frames) => {
            use std::time::{Duration, Instant};
            let mut last_check = Instant::now();
            let mut sent = false;
            let mut last = None;
            let playback = (|| -> Result<(), String> {
                while let Ok(colors) = frames.recv_timeout(Duration::from_secs(2)) {
                    if last_check.elapsed() >= Duration::from_millis(500) {
                        conflicts()?;
                        last_check = Instant::now();
                    }
                    if last.as_ref() == Some(&colors) {
                        continue;
                    }
                    last = Some(colors);
                    sent = true;
                    device
                        .send_feature_report(&rgb(&colors))
                        .map_err(|_| "Playback transfer failed.")?;
                }
                Ok(())
            })();
            if sent && device.write(&restore()).ok() != Some(65) {
                return Err("Playback stopped. Reconnect USB to restore onboard lighting.".into());
            }
            playback?;
            return Ok(Reply::Message(
                "Playback ended. Check onboard lighting.".into(),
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
    Ok(Reply::Message(
        "Command sent • Check the keyboard. No profile was saved.".into(),
    ))
}

// A named object prevents concurrent transactions from multiple instances.
struct ControllerGuard(HANDLE);
impl ControllerGuard {
    fn acquire() -> Result<Self, String> {
        unsafe {
            let h = windows_sys::Win32::System::Threading::CreateMutexW(
                std::ptr::null(),
                0,
                windows_sys::w!("Local\\ApexProControl1610"),
            );
            if h.is_null() {
                return Err("Cannot reserve the keyboard.".into());
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(h);
                return Err("Another instance is using the keyboard.".into());
            }
            Ok(Self(h))
        }
    }
}
impl Drop for ControllerGuard {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
struct SlotReader<'a>(&'a hidapi::HidDevice);
impl profiles::Reader for SlotReader<'_> {
    fn begin(&mut self, req: &[u8; 65]) -> Result<(), String> {
        if self.0.write(req).map_err(|_| "Slot request failed.")? != req.len() {
            return Err("Incomplete slot request.".into());
        }
        let mut ack = [0; 65];
        let n = self
            .0
            .read_timeout(&mut ack, 750)
            .map_err(|_| "Slot read failed.")?;
        let valid = match n {
            64 => ack[..2] == [0x85, 1],
            65 => ack[..3] == [0, 0x85, 1],
            _ => false,
        };
        if !valid {
            return Err("No valid slot acknowledgement. Read cancelled.".into());
        }
        Ok(())
    }
    fn window(&mut self, select: &[u8; 643], dest: &mut [u8]) -> Result<(), String> {
        if dest.len() > 512 {
            return Err("Invalid read size.".into());
        }
        self.0
            .send_feature_report(select)
            .map_err(|_| "Could not select profile data.")?;
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut buf = [0; 643];
        let n = self
            .0
            .get_feature_report(&mut buf)
            .map_err(|_| "Could not read profile data.")?;
        if n != buf.len() || buf[0] != 0 {
            return Err("Invalid profile response.".into());
        }
        dest.copy_from_slice(&buf[1..=dest.len()]);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires an attached Apex Pro with GG and other controllers exited"]
    fn physical_display() {
        println!("{:?}", run(Request::Firmware).unwrap());
        let result = run(Request::Feature(Box::new(rgb(&[0x205070; 256]))));
        std::thread::sleep(std::time::Duration::from_millis(750));
        let released = run(Request::Restore);
        result.unwrap();
        released.unwrap();
    }
}

#[test]
#[ignore = "Physical 4.16.8 board and closed controllers required"]
fn physical_slot_reads() {
    match run(Request::Slots).unwrap() {
        Reply::Slots(data) => assert_eq!(data.len(), 5),
        _ => panic!("Missing slots"),
    }
}
#[test]
#[ignore = "requires five private links and exclusive access to a physical Apex Pro"]
fn physical_link_reads() {
    let dir = std::path::PathBuf::from(std::env::var_os("APEX_LINK_DIR").unwrap());
    let Reply::Slots(slots) = run(Request::Slots).unwrap() else {
        panic!("Expected slots")
    };
    assert_eq!(slots.len(), 5);
    for slot in slots {
        let n = slot.stored.number;
        let bytes = std::fs::read(dir.join(format!("Slot-{n}.apexlink"))).unwrap();
        let base = preview::Snapshot::paired(&bytes, slot.stored)
            .expect("Stored profile differs from link");
        assert_eq!(base.slot, n);
        println!(
            "Slot {n}: {} / preview eligible {}",
            slot.detail,
            slot.primary.matches(&base.prepare(None).unwrap())
        );
    }
}

pub const TRANSFER_UNCERTAIN: &str = "Preview result unknown. Check the keyboard in GG.";

#[test]
#[ignore = "Brief low brightness motion playback on one physical keyboard. Exit GG first."]
fn physical_motion() {
    use std::{sync::mpsc, time::Duration};
    let (tx, rx) = mpsc::sync_channel(1);
    let worker = std::thread::spawn(move || run(Request::Playback(rx)));
    let mut scene = studio::Studio::default();
    scene.layer_mut(0).effect = 2;
    scene.layer_mut(0).period = 2;
    scene.brightness = 22;
    for n in 0..40 {
        tx.send(scene.at(n * 50)).expect("Playback ended early");
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(tx);
    worker.join().unwrap().expect("Failed to release playback");
}

#[test]
#[ignore = "Local library and physical Apex Pro required. Brief synthetic reaction playback."]
fn physical_reactions() {
    use std::{sync::mpsc, time::Duration};
    let lib = scene::Library::parse(&std::fs::read("target/Scenes.apexrgb").unwrap()).unwrap();
    let mut scene = studio::Studio::default();
    scene.brightness = 18;
    scene.slot_mut(0).base = 9;
    scene.slot_mut(0).library = lib.id;
    scene.slot_mut(0).kind = 3;
    let mut events = scene::Events::default();
    let (tx, rx) = mpsc::sync_channel(1);
    let worker = std::thread::spawn(move || run(Request::Playback(rx)));
    for i in 0..48 {
        if i == 4 {
            events.hit(i * 50, 4);
        }
        if i == 20 {
            scene.slot_mut(0).kind = 2;
            events.hit(i * 50, 7);
        }
        if i == 36 {
            scene.slot_mut(0).kind = 1;
            events.hit(i * 50, 26);
        }
        tx.send(scene.render(i * 50, &lib, &events)).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(tx);
    worker.join().unwrap().unwrap();
}

#[test]
#[ignore = "Explicit return to onboard lighting on attached 1610"]
fn physical_release_only() {
    run(Request::Restore).unwrap();
}

#[test]
#[ignore = "One solid frame matching the Nordic GG 105-zone report"]
fn physical_nordic_coral() {
    let frame = rgb(&[0xff646e; 256]);
    assert_eq!(frame[2], 105);
    run(Request::Feature(Box::new(frame))).unwrap();
}

fn sensor_request(id: usize) -> Option<([u8; 65], usize)> {
    let index = profiles::SCAN_ORDER
        .iter()
        .position(|v| *v as usize == id)?;
    let mut req = [0; 65];
    req[1] = 0xd7;
    req[2] = 1 + (index / 14) as u8;
    Some((req, index % 14))
}
fn filtered(body: &[u8], column: usize) -> Option<u16> {
    if column >= 14
        || body.len() != 64
        || body[56..] != [0; 8]
        || body[..56].iter().all(|v| *v == 0)
    {
        return None;
    }
    let offset = 28 + column * 2;
    Some(u16::from_le_bytes([body[offset], body[offset + 1]]))
}
fn monitor(
    device: &hidapi::HidDevice,
    board: [u8; 32],
    tx: std::sync::mpsc::SyncSender<Sweep>,
) -> Result<Reply, String> {
    use std::time::{Duration, Instant};
    let banks: Vec<_> = profiles::SCAN_ORDER
        .chunks(14)
        .map(|ids| (sensor_request(ids[0] as usize).unwrap().0, ids))
        .collect();
    let start = Instant::now();
    let mut body = [0; 65];
    // Reports have no bank echo. One synchronous transaction at a time. Fail on
    // pending data, malformed input or timeouts. Never resync by guessing.
    for i in 0..1200 {
        if start.elapsed() >= Duration::from_secs(60) {
            break;
        }
        let tick = Instant::now();
        if i % 10 == 0 {
            conflicts()?;
        }
        let mut frame = Sweep {
            board,
            values: [0; 256],
        };
        for (req, ids) in &banks {
            if device.read_timeout(&mut body, 2).ok() != Some(0) {
                return Err("Unexpected pending input. Restart the monitor.".into());
            }
            if device.write(req).ok() != Some(65) {
                return Err("Sensor request failed.".into());
            }
            let n = device
                .read_timeout(&mut body, 650)
                .map_err(|_| "Sensor read failed.")?;
            for (col, &id) in ids.iter().enumerate() {
                frame.values[id as usize] = filtered(&body[..n], col)
                    .ok_or("Missing or unexpected Hall response. Monitor stopped.")?;
            }
        }
        match tx.try_send(frame) {
            Ok(()) => (),
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => break,
            Err(std::sync::mpsc::TrySendError::Full(_)) => {
                return Err("Display stalled. Monitor stopped.".into());
            }
        }
        std::thread::sleep(Duration::from_millis(50).saturating_sub(tick.elapsed()));
    }
    Ok(Reply::Message(
        "Hall monitoring ended. Live history discarded.".into(),
    ))
}
#[test]
fn sensor_frames() {
    let (req, i) = sensor_request(4).unwrap();
    assert_eq!(&req[..3], &[0, 0xd7, 3]);
    assert_eq!(i, 1);
    assert!(req[3..].iter().all(|x| *x == 0));
    assert!(sensor_request(0).is_none());
    let mut b = [0; 64];
    assert!(filtered(&b, i).is_none());
    b[30] = 42;
    b[31] = 1;
    assert_eq!(filtered(&b, i), Some(298));
    assert!(filtered(&b[..63], i).is_none());
    b[63] = 1;
    assert!(filtered(&b, i).is_none());
}
#[test]
#[ignore = "Full sweeps with an A-key summary. Keep A released during the first second."]
fn physical_hall_a() {
    let (tx, rx) = std::sync::mpsc::sync_channel(3);
    let worker = std::thread::spawn(move || run(Request::Hall { tx }));
    let mut baseline = Vec::new();
    let (mut low, mut high, mut end, mut count) = (u16::MAX, 0, 0, 0);
    for frame in rx.iter().take(450) {
        let v = frame.values[4];
        if count < 12 {
            baseline.push(v);
        }
        count += 1;
        low = low.min(v);
        high = high.max(v);
        end = v;
    }
    drop(rx);
    worker.join().unwrap().unwrap();
    baseline.sort();
    assert_eq!(count, 450);
    println!(
        "A only: count={count} rest={} minimum={low} maximum={high} end={end}",
        baseline[6]
    );
}

#[test]
#[ignore = "Read-only full-board Hall timing check, no key history retained"]
fn physical_sweeps() {
    let (tx, rx) = std::sync::mpsc::sync_channel(3);
    let worker = std::thread::spawn(move || run(Request::Hall { tx }));
    let mut valid = [false; 256];
    let start = std::time::Instant::now();
    let mut count = 0;
    for frame in rx.iter().take(100) {
        count += 1;
        for (ok, v) in valid.iter_mut().zip(frame.values) {
            *ok |= (337..=3959).contains(&v);
        }
    }
    drop(rx);
    worker.join().unwrap().unwrap();
    let keys = layout()
        .into_iter()
        .filter(|k| actuation::adjustable(k.id))
        .collect::<Vec<_>>();
    println!(
        "{} sweeps in {:?}, {}/{} switches in range",
        count,
        start.elapsed(),
        keys.iter().filter(|k| valid[k.id]).count(),
        keys.len()
    );
    assert_eq!(count, 100);
    assert!(keys.iter().all(|k| valid[k.id]));
}
