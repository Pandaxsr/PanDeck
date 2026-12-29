//! Bilgisayarın durumu: sıcaklık, kullanım, bellek, disk, ağ, pil ve en çok kaynak kullanan programlar.
//! Yalnızca bir panel açık olduğu sürece ölçülür; ekran kartı da yalnızca istenince veya zorlanınca sorulur ki dizüstünde uyuyabilsin.
use crate::{front, mixer};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, c_void};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{s, w, HSTRING, PCSTR, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, FreeLibrary, FILETIME, HMODULE};
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Performance::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

/// Tuşa konabilen ölçüler; geçmişteki sıra da budur.
pub const METRICS: [(&str, &str); 6] = [("cpu-temp", "İşlemci sıcaklığı"), ("cpu", "İşlemci"), ("gpu-temp", "Ekran kartı sıcaklığı"), ("gpu", "Ekran kartı"), ("ram", "Bellek"), ("vram", "Ekran belleği")];

pub const STEP: u64 = 2; // saniye
const KEEP: usize = 150; // 5 dakika
const IDLE: Duration = Duration::from_secs(12);
const DEAD: u32 = 45; // bu kadar ölçüm hiç kıpırdamayan sıcaklık algılayıcısı gerçek değildir

/// Sıcaklık uyarısının varsayılan sınırları: işlemci, ekran kartı. 0 kapalı demektir.
pub const LIMITS: [u32; 2] = [95, 85];
const HOLD: u32 = 5; // sınır bu kadar ölçüm (10 sn) aşılırsa uyarılır; aynı süre 5 derece altında kalınca biter
const LOAD_EVERY: u32 = 5;
const LOAD: f64 = 25.0; // ekran kartı bu yükün altındayken ısınmaz, uyandırılmaz

type Sample = [Option<f64>; 6];

#[derive(Default, Clone, Copy)]
struct Guard { over: u32, under: u32, id: u64 }
impl Guard {
    /// `id` sıfırdan farklıysa uyarı sürüyor; her yeni uyarı yeni numara alır.
    fn step(&mut self, temp: Option<f64>, limit: u32, now: u64) {
        if limit == 0 { return *self = Guard::default(); }
        let (temp, limit) = (temp.unwrap_or(0.0), limit as f64);
        self.over = if temp >= limit { self.over + 1 } else { 0 };
        self.under = if temp < limit - 5.0 { self.under + 1 } else { 0 };
        if self.id == 0 && self.over >= HOLD { self.id = now; }
        if self.id != 0 && self.under >= HOLD { self.id = 0; }
    }
}

struct Shared { limits: [u32; 2], guards: [Guard; 2], running: bool, any: Option<Instant>, gpu: Option<Instant>, top: Option<Instant>, last: Option<Instant>, history: VecDeque<Sample>, info: Value }
static SHARED: Mutex<Shared> = Mutex::new(Shared { limits: [0; 2], guards: [Guard { over: 0, under: 0, id: 0 }; 2], running: false, any: None, gpu: None, top: None, last: None, history: VecDeque::new(), info: Value::Null });

fn shared() -> std::sync::MutexGuard<'static, Shared> { SHARED.lock().unwrap_or_else(|e| e.into_inner()) }
fn wanted(t: Option<Instant>) -> bool { t.is_some_and(|t| t.elapsed() < IDLE) }

fn ask(gpu: bool, top: bool) {
    let mut s = shared();
    let now = Some(Instant::now());
    s.any = now;
    if gpu { s.gpu = now; }
    if top { s.top = now; }
    if !s.running {
        s.running = true;
        if s.last.is_none_or(|t| t.elapsed() > IDLE) { s.history.clear(); s.info = Value::Null; s.guards = Default::default(); }
        std::thread::spawn(|| {
            struct Done;
            impl Drop for Done { fn drop(&mut self) { if std::thread::panicking() { shared().running = false; } } }
            let _done = Done;
            watch();
        });
    }
}

// ---------- Windows sayaçları ----------
struct Counters { query: PDH_HQUERY }

impl Counters {
    fn open() -> Option<Counters> {
        let mut query = PDH_HQUERY::default();
        (unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } == 0).then_some(Counters { query })
    }
    fn add(&self, path: &str) -> Option<PDH_HCOUNTER> {
        let mut c = PDH_HCOUNTER::default();
        (unsafe { PdhAddEnglishCounterW(self.query, &HSTRING::from(path), 0, &mut c) } == 0).then_some(c)
    }
    fn collect(&self) { unsafe { PdhCollectQueryData(self.query); } }
    fn read(&self, counter: Option<PDH_HCOUNTER>) -> Vec<(String, f64)> {
        let Some(counter) = counter else { return vec![] };
        let (mut size, mut count) = (0u32, 0u32);
        unsafe {
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None) != PDH_MORE_DATA { return vec![]; }
            let mut buf = vec![0u64; size as usize / 8 + 1]; // 8 bayt hizalı
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items)) != 0 { return vec![]; }
            std::slice::from_raw_parts(items, count as usize).iter().filter(|i| i.FmtValue.CStatus <= 1)
                .map(|i| (i.szName.to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue)).collect()
        }
    }
}
impl Drop for Counters { fn drop(&mut self) { unsafe { PdhCloseQuery(self.query); } } }

fn largest(list: &[(String, f64)]) -> Option<f64> { list.iter().map(|x| x.1).filter(|v| v.is_finite()).reduce(f64::max) }

/// En yoğun ekran kartının 3B motoru: her programın payı ayrı satırdır, karta göre toplanır.
fn busiest(list: &[(String, f64)]) -> Option<f64> {
    let mut by: HashMap<&str, f64> = HashMap::new();
    for (name, v) in list {
        let Some(i) = name.find("luid_") else { continue };
        *by.entry(&name[i..]).or_default() += v;
    }
    by.into_values().reduce(f64::max).map(|v| v.min(100.0))
}

// ---------- NVIDIA ----------
type Dev = *mut c_void;
#[repr(C)] #[derive(Default)] struct Rates { gpu: u32, memory: u32 }
#[repr(C)] #[derive(Default)] struct Memory { version: u32, total: u64, reserved: u64, free: u64, used: u64 }

struct Nvidia {
    module: HMODULE, dev: Dev, name: String,
    temperature: unsafe extern "C" fn(Dev, u32, *mut u32) -> i32, rates: unsafe extern "C" fn(Dev, *mut Rates) -> i32,
    memory: unsafe extern "C" fn(Dev, *mut Memory) -> i32, power: unsafe extern "C" fn(Dev, *mut u32) -> i32, shutdown: unsafe extern "C" fn() -> i32,
}

impl Nvidia {
    fn open() -> Option<Nvidia> {
        unsafe {
            let module = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let run = || -> Option<Nvidia> {
                macro_rules! get { ($n:literal, $t:ty) => { std::mem::transmute::<unsafe extern "system" fn() -> isize, $t>(GetProcAddress(module, s!($n))?) } }
                let init = get!("nvmlInit_v2", unsafe extern "C" fn() -> i32);
                let handle = get!("nvmlDeviceGetHandleByIndex_v2", unsafe extern "C" fn(u32, *mut Dev) -> i32);
                let name_of = get!("nvmlDeviceGetName", unsafe extern "C" fn(Dev, *mut c_char, u32) -> i32);
                let mut n = Nvidia { module, dev: std::ptr::null_mut(), name: String::new(),
                    temperature: get!("nvmlDeviceGetTemperature", unsafe extern "C" fn(Dev, u32, *mut u32) -> i32),
                    rates: get!("nvmlDeviceGetUtilizationRates", unsafe extern "C" fn(Dev, *mut Rates) -> i32),
                    memory: get!("nvmlDeviceGetMemoryInfo_v2", unsafe extern "C" fn(Dev, *mut Memory) -> i32),
                    power: get!("nvmlDeviceGetPowerUsage", unsafe extern "C" fn(Dev, *mut u32) -> i32),
                    shutdown: get!("nvmlShutdown", unsafe extern "C" fn() -> i32) };
                let mut name = [0u8; 96];
                if init() != 0 { std::mem::forget(n); return None; }
                if handle(0, &mut n.dev) != 0 { (n.shutdown)(); std::mem::forget(n); return None; }
                if name_of(n.dev, name.as_mut_ptr() as *mut c_char, 96) == 0 { n.name = PCSTR(name.as_ptr()).to_string().unwrap_or_default().replace("NVIDIA ", ""); }
                Some(n)
            };
            let found = run();
            if found.is_none() { let _ = FreeLibrary(module); }
            found
        }
    }
    fn temp(&self) -> Option<f64> { let mut v = 0; (unsafe { (self.temperature)(self.dev, 0, &mut v) } == 0).then_some(v as f64) }
    fn usage(&self) -> Option<f64> { let mut v = Rates::default(); (unsafe { (self.rates)(self.dev, &mut v) } == 0).then_some(v.gpu as f64) }
    fn mem(&self) -> Option<(u64, u64)> { let mut v = Memory { version: size_of::<Memory>() as u32 | 2 << 24, ..Default::default() }; (unsafe { (self.memory)(self.dev, &mut v) } == 0 && v.total > 0).then_some((v.used, v.total)) }
    fn watts(&self) -> Option<f64> { let mut v = 0; (unsafe { (self.power)(self.dev, &mut v) } == 0).then_some(v as f64 / 1000.0) }
}
impl Drop for Nvidia { fn drop(&mut self) { unsafe { (self.shutdown)(); let _ = FreeLibrary(self.module); } } }

// ---------- Diğer bilgiler ----------
fn cpu_name() -> String {
    let mut buf = [0u16; 128];
    let mut size = 256u32;
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"), w!("ProcessorNameString"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) };
    if r.0 != 0 { return String::new(); }
    tidy(String::from_utf16_lossy(&buf).trim_end_matches('\0'))
}

/// "12th Gen Intel(R) Core(TM) i7-13700H @ 2.3GHz" -> "Intel Core i7-13700H"
fn tidy(name: &str) -> String {
    let name = name.split(" @").next().unwrap_or("").replace("(R)", "").replace("(TM)", "").replace(" CPU", "");
    let name = name.split_once(" Gen ").map(|x| x.1.to_string()).unwrap_or(name);
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ram() -> Option<(u64, u64)> {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    Some((m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys))
}

fn disks() -> Vec<Value> {
    let drives = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|i| drives >> i & 1 == 1).filter_map(|i| {
        let letter = (b'A' + i) as char;
        let root = HSTRING::from(format!("{letter}:\\"));
        let (mut free, mut total) = (0u64, 0u64);
        unsafe {
            if GetDriveTypeW(&root) != 3 { return None; } // yalnızca sabit diskler
            GetDiskFreeSpaceExW(&root, None, Some(&mut total), Some(&mut free)).ok()?;
        }
        Some(json!({ "name": letter.to_string(), "free": free, "total": total }))
    }).collect()
}

fn battery() -> Value {
    let mut p = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut p) }.is_err() || p.BatteryFlag & 128 != 0 || p.BatteryLifePercent > 100 { return Value::Null; }
    json!({ "percent": p.BatteryLifePercent, "plugged": p.ACLineStatus == 1 })
}

struct Seen { born: u64, time: u64, path: String }

fn ticks(f: FILETIME) -> u64 { (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64 }

/// Programların işlemci payı ve belleği; aynı programın bütün işlemleri toplanır. Windows'un kapalı tuttuğu sistem işlemleri görünmez.
fn programs(seen: &mut HashMap<u32, Seen>, since: &mut Option<Instant>) -> Value {
    let mut pids = vec![0u32; 4096];
    let mut used = 0u32;
    if !unsafe { K32EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut used) }.as_bool() { return Value::Null; }
    pids.truncate(used as usize / 4);
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
    let span = since.map(|t| t.elapsed().as_secs_f64() * 1e7 * cores);
    *since = Some(Instant::now());
    let mut next = HashMap::new();
    let mut by: HashMap<String, (f64, u64)> = HashMap::new();
    for pid in pids.into_iter().filter(|p| *p > 4) {
        let Ok(h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else { continue };
        let (mut born, mut end, mut kernel, mut user) = Default::default();
        let mut m = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
        let (timed, memory) = unsafe {
            let timed = GetProcessTimes(h, &mut born, &mut end, &mut kernel, &mut user).is_ok();
            let p = &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS;
            let memory = if K32GetProcessMemoryInfo(h, p, m.cb).as_bool() { m.PrivateWorkingSetSize }
                else if K32GetProcessMemoryInfo(h, p, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).as_bool() { m.PrivateUsage } else { 0 }; // eski Windows
            let _ = CloseHandle(h);
            (timed, memory as u64)
        };
        if !timed { continue; }
        let (born, time) = (ticks(born), ticks(kernel) + ticks(user));
        let old = seen.remove(&pid).filter(|s| s.born == born);
        let before = old.as_ref().map(|s| s.time);
        let Some(path) = old.map(|s| s.path).or_else(|| front::path_of(pid)) else { continue };
        let e = by.entry(path.clone()).or_default();
        if let (Some(before), Some(span)) = (before, span) { e.0 += time.saturating_sub(before) as f64 * 100.0 / span; }
        e.1 += memory;
        next.insert(pid, Seen { born, time, path });
    }
    *seen = next;
    let mut list: Vec<(String, (f64, u64))> = by.into_iter().collect();
    let show = |l: &[(String, (f64, u64))]| -> Vec<Value> {
        l.iter().take(6).map(|(path, (cpu, memory))| {
            let host = path.to_lowercase().ends_with("\\svchost.exe");
            json!({ "name": if host { "Windows hizmetleri".into() } else { mixer::friendly(path) }, "image": mixer::image_for(path), "cpu": (cpu * 10.0).round() / 10.0, "memory": memory })
        }).collect()
    };
    list.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    let cpu = if span.is_some() { show(&list) } else { vec![] };
    list.sort_by_key(|p| std::cmp::Reverse(p.1.1));
    json!({ "cpu": cpu, "memory": show(&list) })
}

// ---------- Ölçüm ----------
/// Algılayıcı saniyeler içinde 25 derece oynayabiliyor; son üç ölçümün ortalaması gösterilir.
struct Heat { recent: VecDeque<f64>, last: f64, still: u32 }
impl Heat {
    fn add(&mut self, zones: &[(String, f64)]) -> Option<f64> {
        let v = zones.iter().map(|z| z.1 / 10.0 - 273.15).filter(|v| (5.0..=125.0).contains(v)).reduce(f64::max)?;
        self.still = if v == self.last { self.still.saturating_add(1) } else { 0 };
        self.last = v;
        self.recent.push_back(v);
        if self.recent.len() > 3 { self.recent.pop_front(); }
        (self.still < DEAD).then(|| self.recent.iter().sum::<f64>() / self.recent.len() as f64)
    }
}

fn watch() {
    let Some(counters) = Counters::open() else { shared().running = false; return crate::log("Windows sayaçları açılamadı.") };
    let cpu = counters.add(r"\Processor Information(_Total)\% Processor Utility").or_else(|| counters.add(r"\Processor Information(_Total)\% Processor Time"));
    let heat = counters.add(r"\Thermal Zone Information(*)\High Precision Temperature");
    let (down, up) = (counters.add(r"\Network Interface(*)\Bytes Received/sec"), counters.add(r"\Network Interface(*)\Bytes Sent/sec"));
    let (mut engines, mut adapters, mut nvidia, mut tried) = (None, None, None::<Nvidia>, false);
    let cpu_name = cpu_name();
    let mut sensor = Heat { recent: VecDeque::new(), last: f64::NAN, still: 0 };
    let (mut seen, mut since) = (HashMap::new(), None);
    counters.collect();
    std::thread::sleep(Duration::from_millis(400));
    let (mut load, mut busy, mut tick) = (None::<(Counters, Option<PDH_HCOUNTER>)>, false, 0u32);
    loop {
        let started = Instant::now();
        let (asked, top, watched, alarm) = { let s = shared(); (wanted(s.gpu), wanted(s.top), s.limits[1] > 0, s.guards[1].id != 0) };
        // Uyarı için ekran kartının sıcaklığı yalnızca kart çalışırken sorulur; yük Windows'tan okunur, kartı uyandırmaz.
        if !watched || (tried && nvidia.is_none()) { load = None; busy = false; }
        else if tick % LOAD_EVERY == 0 {
            if load.is_none() { load = Counters::open().map(|c| { let e = c.add(r"\GPU Engine(*)\Utilization Percentage"); (c, e) }); }
            if let Some((c, e)) = &load { c.collect(); busy = busiest(&c.read(*e)).is_some_and(|v| v >= LOAD); }
        }
        tick = tick.wrapping_add(1);
        let gpu = asked || busy || alarm;
        if gpu && !tried {
            tried = true;
            nvidia = Nvidia::open();
            if nvidia.is_none() { // AMD ve Intel: kullanım Windows'tan gelir, sıcaklık okunamaz
                engines = counters.add(r"\GPU Engine(*engtype_3D)\Utilization Percentage");
                adapters = counters.add(r"\GPU Adapter Memory(*)\Dedicated Usage");
            }
        }
        if !gpu && tried && nvidia.is_some() { nvidia = None; tried = false; }
        counters.collect();
        let ram = ram();
        let temp = sensor.add(&counters.read(heat));
        let usage = largest(&counters.read(cpu)).map(|v| v.clamp(0.0, 100.0));
        let (gpu_temp, gpu_usage, vram) = match &nvidia {
            Some(n) => (n.temp(), n.usage(), n.mem().map(|m| (m.0, Some(m.1)))),
            None if gpu => (None, busiest(&counters.read(engines)), largest(&counters.read(adapters)).map(|v| (v as u64, None))),
            None => (None, None, None),
        };
        let share = |used: u64, total: u64| used as f64 * 100.0 / total as f64;
        let sample: Sample = [temp, usage, gpu_temp, gpu_usage, ram.map(|r| share(r.0, r.1)), vram.and_then(|v| v.1.map(|t| share(v.0, t)))];
        let programs = if top { programs(&mut seen, &mut since) } else { seen.clear(); since = None; Value::Null };
        let info = json!({ "cpuName": cpu_name, "gpuName": nvidia.as_ref().map(|n| n.name.as_str()), "watts": nvidia.as_ref().and_then(|n| n.watts()).map(|v| v.round()),
            "ram": ram.map(|r| [r.0, r.1]), "vram": vram.map(|v| json!([v.0, v.1])), "disks": if top { disks() } else { vec![] }, "battery": battery(),
            "down": largest(&counters.read(down)).map(|v| v.round()), "up": largest(&counters.read(up)).map(|v| v.round()), "programs": programs });
        {
            let mut s = shared();
            s.info = info;
            s.last = Some(Instant::now());
            s.history.push_back(sample);
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(1);
            let limits = s.limits;
            for (i, metric) in [0, 2].into_iter().enumerate() {
                let before = s.guards[i].id;
                s.guards[i].step(sample[metric], limits[i], now + i as u64);
                if before == 0 && s.guards[i].id != 0 { crate::log(&format!("Sıcaklık uyarısı: {} {:.0} derece", METRICS[metric].1, sample[metric].unwrap_or(0.0))); }
            }
            if s.history.len() > KEEP { s.history.pop_front(); }
            if !wanted(s.any) { s.running = false; return; }
        }
        std::thread::sleep(Duration::from_secs(STEP).saturating_sub(started.elapsed()));
    }
}

fn level(metric: &str, v: f64) -> &'static str {
    let (warm, hot) = match metric { "cpu-temp" => (85.0, 95.0), "gpu-temp" => (78.0, 85.0), "ram" | "vram" => (85.0, 95.0), _ => return "" };
    if v >= hot { "hot" } else if v >= warm { "warm" } else { "" }
}

/// Tuşlarda görünen değerler.
pub fn states(buttons: &[(String, String)]) -> Map<String, Value> {
    if buttons.is_empty() { return Map::new(); }
    ask(buttons.iter().any(|b| b.1.contains("gpu") || b.1 == "vram"), false);
    let s = shared();
    let now = s.history.back().copied().unwrap_or_default();
    buttons.iter().filter_map(|(id, metric)| {
        let i = METRICS.iter().position(|m| m.0 == metric)?;
        Some((id.clone(), match now[i] {
            Some(v) => json!({ "state": level(metric, v), "value": v.round() }),
            None => json!({ "state": "", "value": Value::Null }),
        }))
    }).collect()
}

/// Süren sıcaklık uyarıları. Açık her panel sorar; böylece panel açık olduğu sürece sıcaklık izlenir.
pub fn alerts(limits: [u32; 2]) -> Value {
    shared().limits = limits;
    if limits == [0; 2] { return json!([]); }
    ask(false, false);
    let s = shared();
    if !wanted(s.last) { return json!([]); }
    let now = s.history.back().copied().unwrap_or_default();
    [("İşlemci", 0), ("Ekran kartı", 2)].iter().zip(s.guards).filter(|(_, g)| g.id != 0)
        .map(|((name, i), g)| json!({ "id": g.id, "name": name, "temp": now[*i].map(f64::round) })).collect()
}

/// Bilgisayar ekranı.
pub fn view() -> Value {
    ask(true, true);
    let s = shared();
    let series: Map<String, Value> = METRICS.iter().enumerate().map(|(i, (id, _))| {
        let now = s.history.back().and_then(|h| h[i]);
        (id.to_string(), json!({ "now": now.map(f64::round), "level": now.map(|v| level(id, v)).unwrap_or(""), "past": s.history.iter().map(|h| h[i].map(f64::round)).collect::<Vec<_>>() }))
    }).collect();
    json!({ "step": STEP, "keep": KEEP, "series": series, "info": s.info })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_levels() {
        assert_eq!(tidy("12th Gen Intel(R) Core(TM) i7-13700H"), "Intel Core i7-13700H");
        assert_eq!(tidy("Intel(R) Core(TM) i5-9400F CPU @ 2.90GHz"), "Intel Core i5-9400F");
        assert_eq!(tidy("AMD Ryzen 7 5800X 8-Core Processor   "), "AMD Ryzen 7 5800X 8-Core Processor");
        assert_eq!([level("cpu-temp", 84.0), level("cpu-temp", 85.0), level("cpu-temp", 95.0), level("cpu", 100.0)], ["", "warm", "hot", ""]);
    }
    #[test]
    fn alert_holds() {
        let mut g = Guard::default();
        let mut run = |g: &mut Guard, t: f64, n: u32, id: u64| { for _ in 0..n { g.step(Some(t), 95, id); } g.id };
        assert_eq!(run(&mut g, 99.0, HOLD - 1, 1), 0); // kısa sıçrama
        assert_eq!(run(&mut g, 94.0, 1, 1), 0);
        assert_eq!(run(&mut g, 95.0, HOLD, 2), 2);
        assert_eq!(run(&mut g, 91.0, 50, 3), 2); // sınırın hemen altında gidip gelmez
        assert_eq!(run(&mut g, 89.0, HOLD, 3), 0);
        assert_eq!(run(&mut g, 96.0, HOLD, 4), 4);
        g.step(Some(99.0), 0, 5);
        assert_eq!(g.id, 0);
    }
    #[test]
    fn sensors() {
        let zone = |c: f64| vec![("a".to_string(), (c + 273.15) * 10.0), ("b".to_string(), 0.0)];
        let mut h = Heat { recent: VecDeque::new(), last: f64::NAN, still: 0 };
        assert!((h.add(&zone(60.0)).unwrap() - 60.0).abs() < 0.01);
        assert!((h.add(&zone(90.0)).unwrap() - 75.0).abs() < 0.01);
        for _ in 0..DEAD { h.add(&zone(28.0)); }
        assert_eq!(h.add(&zone(28.0)), None); // donmuş algılayıcı
        assert!(h.add(&zone(29.0)).is_some());
        let e = |n: &str, v| (n.to_string(), v);
        assert_eq!(busiest(&[e("pid_1_luid_A_engtype_3D", 10.0), e("pid_2_luid_A_engtype_3D", 15.0), e("pid_1_luid_B_engtype_3D", 20.0)]), Some(25.0));
        assert_eq!(busiest(&[]), None);
    }
}
