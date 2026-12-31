#![windows_subsystem = "windows"]

mod bt;
mod icon;
mod pad;
mod proto;

use icon::Kind;
use proto::{Battery, Mouse};
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{TrayIcon, TrayIconBuilder};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, TranslateMessage, WM_APP,
};

const WM_STATE: u32 = WM_APP + 1;
const HEADSET_POLL: Duration = Duration::from_secs(20);
const PAD_POLL: Duration = Duration::from_secs(60);
const PAD_RETRY: Duration = Duration::from_secs(10);
const DPI_POLL: Duration = Duration::from_secs(3);
const BATTERY_POLL: Duration = Duration::from_secs(60);
const RECONNECT: Duration = Duration::from_secs(5);
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "RapooTray";

#[derive(Clone, Debug, Default, PartialEq)]
struct State {
    connected: bool,
    battery: Option<Battery>,
    dpi_table: Vec<u32>,
    dpi_index: Option<u8>,
}

enum Cmd {
    SetDpi(u8),
    Refresh,
}

fn worker(main_tid: u32, tx: mpsc::Sender<State>, rx: mpsc::Receiver<Cmd>) {
    let Ok(mut api) = hidapi::HidApi::new() else { return };
    let mut mouse: Option<Mouse> = None;
    let mut st = State::default();
    let mut last_sent: Option<State> = None;
    let mut next_batt = Instant::now();
    let mut next_dpi = Instant::now();
    loop {
        let wait = next_dpi.min(next_batt).saturating_duration_since(Instant::now());
        let cmd = match rx.recv_timeout(wait) {
            Ok(c) => Some(c),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        };

        if mouse.is_none() {
            mouse = Mouse::open(&mut api);
            if mouse.is_none() {
                st = State::default();
                next_dpi = Instant::now() + RECONNECT;
                next_batt = next_dpi;
            }
        }
        if let Some(m) = &mouse {
            let now = Instant::now();
            let mut force = false;
            match cmd {
                Some(Cmd::SetDpi(i)) => {
                    m.set_dpi_index(i);
                    force = true;
                }
                Some(Cmd::Refresh) => {
                    force = true;
                    next_batt = now;
                }
                None => {}
            }
            let mut ok = true;
            if force || now >= next_dpi || st.dpi_table.is_empty() {
                if st.dpi_table.is_empty() || force {
                    if let Some(t) = m.dpi_table() {
                        st.dpi_table = t;
                    }
                }
                st.dpi_index = m.dpi_index();
                ok &= st.dpi_index.is_some();
                next_dpi = now + DPI_POLL;
            }
            if now >= next_batt {
                st.battery = m.battery();
                next_batt = now + BATTERY_POLL;
            }
            st.connected = ok;
            if !ok {
                // dongle gone or mouse not answering: reopen next time
                mouse = None;
                st.dpi_table.clear();
                st.battery = None;
                next_dpi = now + RECONNECT;
                next_batt = next_dpi;
            }
        }
        if last_sent.as_ref() != Some(&st) {
            last_sent = Some(st.clone());
            if tx.send(st.clone()).is_err() {
                return;
            }
            unsafe { PostThreadMessageW(main_tid, WM_STATE, 0, 0) };
        }
    }
}

/// Polls Windows for connected Bluetooth devices that report battery.
fn bt_worker(main_tid: u32, tx: mpsc::Sender<Vec<Gadget>>) {
    let mut last: Option<Vec<Gadget>> = None;
    loop {
        let now: Vec<Gadget> = bt::headsets()
            .into_iter()
            .map(|h| Gadget {
                key: h.key,
                name: h.name,
                kind: Kind::Headphones,
                battery: Battery { percent: h.percent, charging: false },
                before_charge: None,
            })
            .collect();
        if last.as_ref() != Some(&now) {
            last = Some(now.clone());
            if tx.send(now).is_err() {
                return;
            }
            unsafe { PostThreadMessageW(main_tid, WM_STATE, 0, 0) };
        }
        std::thread::sleep(HEADSET_POLL);
    }
}

/// Polls the gamepad through its receiver; an empty list means it is off or unplugged.
fn pad_worker(main_tid: u32, tx: mpsc::Sender<Vec<Gadget>>) {
    let Ok(mut api) = hidapi::HidApi::new() else { return };
    let mut last: Vec<Gadget> = Vec::new();
    let mut unplugged_level = None;
    loop {
        let battery = pad::battery(&mut api);
        if let Some(b) = battery.filter(|b| !b.charging) {
            unplugged_level = Some(b.percent);
        }
        let now: Vec<Gadget> = battery
            .map(|battery| Gadget {
                key: "pad".into(),
                name: "Machenike G5 Pro".into(),
                kind: Kind::Gamepad,
                battery,
                before_charge: unplugged_level.filter(|_| battery.charging),
            })
            .into_iter()
            .collect();
        let wait = if now.is_empty() { PAD_RETRY } else { PAD_POLL };
        if last != now {
            last = now.clone();
            if tx.send(now).is_err() {
                return;
            }
            unsafe { PostThreadMessageW(main_tid, WM_STATE, 0, 0) };
        }
        std::thread::sleep(wait);
    }
}

/// A battery-only device with its own tray icon, shown while it is connected.
#[derive(Clone, Debug, PartialEq)]
struct Gadget {
    key: String,
    name: String,
    kind: Kind,
    battery: Battery,
    /// Last level seen before the cable went in (gamepad only).
    before_charge: Option<u8>,
}

impl Gadget {
    fn text(&self) -> String {
        match (self.kind, self.battery.charging, self.before_charge) {
            // the gamepad derives its level from voltage, which the charger lifts: the number means nothing
            (Kind::Gamepad, true, Some(p)) => format!("⚡ Заряжается (до зарядки ≈{p}%)"),
            (Kind::Gamepad, true, None) => "⚡ Заряжается".to_string(),
            (Kind::Gamepad, false, _) => format!("Заряд: ≈{}%", self.battery.percent),
            _ => battery_text(self.battery),
        }
    }
}

struct GadgetUi {
    tray: TrayIcon,
    info: MenuItem,
    quit: MenuItem,
    last: Option<Gadget>,
}

impl GadgetUi {
    fn new(g: &Gadget) -> Option<GadgetUi> {
        let menu = Menu::new();
        let title = MenuItem::new(&g.name, false, None);
        let info = MenuItem::new("", false, None);
        let quit = MenuItem::with_id(format!("quit:{}", g.key), "Выход", true, None);
        let _ = menu.append_items(&[&title, &info, &PredefinedMenuItem::separator(), &quit]);
        let tray = TrayIconBuilder::new()
            .with_id(format!("gadget:{}", g.key))
            .with_menu(Box::new(menu))
            .with_icon(icon::render(g.kind, true, None))
            .build()
            .ok()?;
        let mut ui = GadgetUi { tray, info, quit, last: None };
        ui.apply(g);
        Some(ui)
    }

    fn apply(&mut self, g: &Gadget) {
        if self.last.as_ref() == Some(g) {
            return;
        }
        let txt = g.text();
        self.info.set_text(&txt);
        let _ = self.tray.set_tooltip(Some(format!("{}\n{txt}", g.name)));
        let _ = self.tray.set_icon(Some(icon::render(g.kind, true, Some(g.battery))));
        self.last = Some(g.clone());
    }
}

/// One tray icon per connected gadget; dropped (removed) when it disconnects.
fn sync_gadgets(uis: &mut HashMap<String, GadgetUi>, list: &[Gadget]) {
    uis.retain(|k, _| list.iter().any(|g| &g.key == k));
    for g in list {
        match uis.get_mut(&g.key) {
            Some(u) => u.apply(g),
            None => {
                if let Some(u) = GadgetUi::new(g) {
                    uis.insert(g.key.clone(), u);
                }
            }
        }
    }
}

fn battery_text(b: Battery) -> String {
    format!("Заряд: {}%{}", b.percent, if b.charging { " ⚡ заряжается" } else { "" })
}

fn autostart_enabled() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .and_then(|k| k.get_value::<String, _>(APP_NAME))
        .is_ok()
}

fn set_autostart(on: bool) {
    let Ok((key, _)) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(RUN_KEY) else {
        return;
    };
    if on {
        if let Ok(exe) = std::env::current_exe() {
            let _ = key.set_value(APP_NAME, &format!("\"{}\"", exe.display()));
        }
    } else {
        let _ = key.delete_value(APP_NAME);
    }
}

struct Ui {
    tray: TrayIcon,
    info_batt: MenuItem,
    info_dpi: MenuItem,
    dpi_menu: Submenu,
    dpi_items: Vec<CheckMenuItem>,
    dpi_table: Vec<u32>,
    refresh: MenuItem,
    autostart: CheckMenuItem,
    quit: MenuItem,
}

impl Ui {
    fn apply(&mut self, st: &State) {
        let batt_txt = match (st.connected, st.battery) {
            (false, _) => "Мышь не найдена".to_string(),
            (true, None) => "Заряд: нет данных".to_string(),
            (true, Some(b)) => battery_text(b),
        };
        let dpi_txt = match (st.dpi_index, st.dpi_table.get(st.dpi_index.unwrap_or(255) as usize)) {
            (Some(i), Some(v)) => format!("DPI: {} (уровень {}/{})", v, i + 1, st.dpi_table.len()),
            (Some(i), None) => format!("DPI: уровень {}", i + 1),
            _ => "DPI: —".to_string(),
        };
        self.info_batt.set_text(&batt_txt);
        self.info_dpi.set_text(&dpi_txt);

        if st.dpi_table != self.dpi_table {
            for it in self.dpi_items.drain(..) {
                let _ = self.dpi_menu.remove(&it);
            }
            for (i, v) in st.dpi_table.iter().enumerate() {
                let it = CheckMenuItem::with_id(format!("dpi{i}"), format!("{v} DPI"), true, false, None);
                let _ = self.dpi_menu.append(&it);
                self.dpi_items.push(it);
            }
            self.dpi_table = st.dpi_table.clone();
        }
        for (i, it) in self.dpi_items.iter().enumerate() {
            it.set_checked(st.dpi_index == Some(i as u8));
        }
        self.dpi_menu.set_enabled(st.connected && !self.dpi_items.is_empty());

        let _ = self.tray.set_tooltip(Some(format!("Rapoo MT760\n{batt_txt}\n{dpi_txt}")));
        let _ = self.tray.set_icon(Some(icon::render(Kind::Mouse, st.connected, st.battery)));
    }
}

fn main() {
    let main_tid = unsafe { GetCurrentThreadId() };
    let (state_tx, state_rx) = mpsc::channel::<State>();
    let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
    std::thread::spawn(move || worker(main_tid, state_tx, cmd_rx));
    let (bt_tx, bt_rx) = mpsc::channel::<Vec<Gadget>>();
    std::thread::spawn(move || bt_worker(main_tid, bt_tx));
    let (pad_tx, pad_rx) = mpsc::channel::<Vec<Gadget>>();
    std::thread::spawn(move || pad_worker(main_tid, pad_tx));
    let mut headsets: HashMap<String, GadgetUi> = HashMap::new();
    let mut pads: HashMap<String, GadgetUi> = HashMap::new();

    let menu = Menu::new();
    let title = MenuItem::new("Rapoo MT760", false, None);
    let info_batt = MenuItem::new("Заряд: …", false, None);
    let info_dpi = MenuItem::new("DPI: …", false, None);
    let dpi_menu = Submenu::new("Уровень DPI", false);
    let refresh = MenuItem::new("Обновить", true, None);
    let autostart = CheckMenuItem::new("Запускать с Windows", true, autostart_enabled(), None);
    let quit = MenuItem::new("Выход", true, None);
    let _ = menu.append_items(&[
        &title,
        &info_batt,
        &info_dpi,
        &PredefinedMenuItem::separator(),
        &dpi_menu,
        &refresh,
        &PredefinedMenuItem::separator(),
        &autostart,
        &quit,
    ]);

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Rapoo MT760")
        .with_icon(icon::render(Kind::Mouse, false, None))
        .build()
        .expect("tray icon");

    let mut ui = Ui {
        tray,
        info_batt,
        info_dpi,
        dpi_menu,
        dpi_items: Vec::new(),
        dpi_table: Vec::new(),
        refresh,
        autostart,
        quit,
    };

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let r = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if r <= 0 {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        while let Ok(st) = state_rx.try_recv() {
            ui.apply(&st);
        }
        while let Ok(list) = bt_rx.try_recv() {
            sync_gadgets(&mut headsets, &list);
        }
        while let Ok(list) = pad_rx.try_recv() {
            sync_gadgets(&mut pads, &list);
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let id = ev.id();
            if id == ui.quit.id() || headsets.values().chain(pads.values()).any(|g| id == g.quit.id()) {
                return;
            } else if id == ui.refresh.id() {
                let _ = cmd_tx.send(Cmd::Refresh);
            } else if id == ui.autostart.id() {
                set_autostart(ui.autostart.is_checked());
            } else if let Some(i) = id.0.strip_prefix("dpi").and_then(|s| s.parse::<u8>().ok()) {
                // CheckMenuItem toggles itself on click; show the requested level right away
                for (j, it) in ui.dpi_items.iter().enumerate() {
                    it.set_checked(j == i as usize);
                }
                let _ = cmd_tx.send(Cmd::SetDpi(i));
            }
        }
    }
}
