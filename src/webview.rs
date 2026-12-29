//! Windows'un hazır tarayıcı motoru (WebView2). Microsoft'un yükleyici DLL'i taşınmasın diye motor kayıt defterindeki
//! yerinden doğrudan açılır. Arayüzlerin sırası ve kimlikleri Microsoft'un WebView2.idl dosyasındakiyle aynıdır.
#![allow(non_snake_case)]
use std::cell::RefCell;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use windows::core::{s, w, BOOL, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows_core::{implement, interface, IUnknown, Interface};

/// Pencereye gelen haberler.
pub const READY: u32 = WM_APP + 40;
pub const FAILED: u32 = WM_APP + 41; // wp: hata kodu; açılamadı veya tarayıcı çöktü

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color { a: u8, r: u8, g: u8, b: u8 }

#[interface("b96d755e-0319-4e92-a296-23436f46a1fc")]
unsafe trait IEnvironment: IUnknown { unsafe fn CreateController(&self, parent: HWND, done: *mut c_void) -> HRESULT; }

#[interface("4d00c0d1-9434-4eb6-8078-8697a560334f")]
unsafe trait IController: IUnknown {
    unsafe fn get_IsVisible(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_IsVisible(&self, v: BOOL) -> HRESULT;
    unsafe fn get_Bounds(&self, v: *mut RECT) -> HRESULT;
    unsafe fn put_Bounds(&self, v: RECT) -> HRESULT;
    unsafe fn get_ZoomFactor(&self, v: *mut f64) -> HRESULT;
    unsafe fn put_ZoomFactor(&self, v: f64) -> HRESULT;
    unsafe fn add_ZoomFactorChanged(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_ZoomFactorChanged(&self, t: i64) -> HRESULT;
    unsafe fn SetBoundsAndZoomFactor(&self, b: RECT, z: f64) -> HRESULT;
    unsafe fn MoveFocus(&self, reason: i32) -> HRESULT;
    unsafe fn add_MoveFocusRequested(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_MoveFocusRequested(&self, t: i64) -> HRESULT;
    unsafe fn add_GotFocus(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_GotFocus(&self, t: i64) -> HRESULT;
    unsafe fn add_LostFocus(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_LostFocus(&self, t: i64) -> HRESULT;
    unsafe fn add_AcceleratorKeyPressed(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_AcceleratorKeyPressed(&self, t: i64) -> HRESULT;
    unsafe fn get_ParentWindow(&self, v: *mut HWND) -> HRESULT;
    unsafe fn put_ParentWindow(&self, v: HWND) -> HRESULT;
    unsafe fn NotifyParentWindowPositionChanged(&self) -> HRESULT;
    unsafe fn Close(&self) -> HRESULT;
    unsafe fn get_CoreWebView2(&self, v: *mut *mut c_void) -> HRESULT;
}
#[interface("c979903e-d4ca-4228-92eb-47ee3fa96eab")]
unsafe trait IController2: IController {
    unsafe fn get_DefaultBackgroundColor(&self, v: *mut Color) -> HRESULT;
    unsafe fn put_DefaultBackgroundColor(&self, v: Color) -> HRESULT;
}
#[interface("f9614724-5d2b-41dc-aef7-73d62b51543b")]
unsafe trait IController3: IController2 {
    unsafe fn get_RasterizationScale(&self, v: *mut f64) -> HRESULT;
    unsafe fn put_RasterizationScale(&self, v: f64) -> HRESULT;
    unsafe fn get_ShouldDetectMonitorScaleChanges(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_ShouldDetectMonitorScaleChanges(&self, v: BOOL) -> HRESULT;
}
#[interface("76eceacb-0462-4d94-ac83-423a6793775e")]
unsafe trait IPage: IUnknown {
    unsafe fn get_Settings(&self, v: *mut *mut c_void) -> HRESULT;
    unsafe fn get_Source(&self, v: *mut *mut u16) -> HRESULT;
    unsafe fn Navigate(&self, url: PCWSTR) -> HRESULT;
    unsafe fn NavigateToString(&self, html: PCWSTR) -> HRESULT;
    unsafe fn add_NavigationStarting(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_NavigationStarting(&self, t: i64) -> HRESULT;
    unsafe fn add_ContentLoading(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_ContentLoading(&self, t: i64) -> HRESULT;
    unsafe fn add_SourceChanged(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_SourceChanged(&self, t: i64) -> HRESULT;
    unsafe fn add_HistoryChanged(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_HistoryChanged(&self, t: i64) -> HRESULT;
    unsafe fn add_NavigationCompleted(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_NavigationCompleted(&self, t: i64) -> HRESULT;
    unsafe fn add_FrameNavigationStarting(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_FrameNavigationStarting(&self, t: i64) -> HRESULT;
    unsafe fn add_FrameNavigationCompleted(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_FrameNavigationCompleted(&self, t: i64) -> HRESULT;
    unsafe fn add_ScriptDialogOpening(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_ScriptDialogOpening(&self, t: i64) -> HRESULT;
    unsafe fn add_PermissionRequested(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_PermissionRequested(&self, t: i64) -> HRESULT;
    unsafe fn add_ProcessFailed(&self, h: *mut c_void, t: *mut i64) -> HRESULT;
    unsafe fn remove_ProcessFailed(&self, t: i64) -> HRESULT;
    unsafe fn AddScriptToExecuteOnDocumentCreated(&self, js: PCWSTR, h: *mut c_void) -> HRESULT;
    unsafe fn RemoveScriptToExecuteOnDocumentCreated(&self, id: PCWSTR) -> HRESULT;
    unsafe fn ExecuteScript(&self, js: PCWSTR, h: *mut c_void) -> HRESULT;
}
#[interface("e562e4f0-d7fa-43ac-8d71-c05150499f00")]
unsafe trait ISettings: IUnknown {
    unsafe fn get_IsScriptEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_IsScriptEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_IsWebMessageEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_IsWebMessageEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_AreDefaultScriptDialogsEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_AreDefaultScriptDialogsEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_IsStatusBarEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_IsStatusBarEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_AreDevToolsEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_AreDevToolsEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_AreDefaultContextMenusEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_AreDefaultContextMenusEnabled(&self, v: BOOL) -> HRESULT;
    unsafe fn get_AreHostObjectsAllowed(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_AreHostObjectsAllowed(&self, v: BOOL) -> HRESULT;
    unsafe fn get_IsZoomControlEnabled(&self, v: *mut BOOL) -> HRESULT;
    unsafe fn put_IsZoomControlEnabled(&self, v: BOOL) -> HRESULT;
}

#[interface("4e8a3389-c9d8-4bd2-b6b5-124fee6cc14d")]
unsafe trait IEnvironmentDone: IUnknown { unsafe fn Invoke(&self, code: HRESULT, env: *mut c_void) -> HRESULT; }
#[interface("6c4819f3-c9b7-4260-8127-c9f5bde7f68c")]
unsafe trait IControllerDone: IUnknown { unsafe fn Invoke(&self, code: HRESULT, controller: *mut c_void) -> HRESULT; }
#[interface("79e0aea4-990b-42d9-aa1d-0fcc2e5bc7f1")]
unsafe trait IProcessFailed: IUnknown { unsafe fn Invoke(&self, page: *mut c_void, args: *mut c_void) -> HRESULT; }

struct View { controller: IController, page: IPage }
/// `Closed`: pencere bu arada kapandı, geç gelen sonuç kullanılmaz.
enum Slot { Closed, Waiting, Open(View) }
thread_local! { static VIEW: RefCell<Slot> = const { RefCell::new(Slot::Closed) }; }

fn tell(window: HWND, message: u32, code: HRESULT) { unsafe { let _ = PostMessageW(Some(window), message, WPARAM(code.0 as u32 as usize), LPARAM(0)); } }
unsafe fn borrow<T: Interface>(raw: *mut c_void) -> Option<T> { IUnknown::from_raw_borrowed(&raw).and_then(|u| u.cast().ok()) }

#[implement(IEnvironmentDone)]
struct EnvironmentDone(isize);
impl IEnvironmentDone_Impl for EnvironmentDone_Impl {
    unsafe fn Invoke(&self, code: HRESULT, env: *mut c_void) -> HRESULT {
        if VIEW.with_borrow(|v| matches!(v, Slot::Closed)) { return S_OK; }
        let Some(env) = borrow::<IEnvironment>(env).filter(|_| code.is_ok()) else { tell(HWND(self.0 as *mut _), FAILED, code); return S_OK };
        let done: IControllerDone = ControllerDone(self.0).into();
        let r = env.CreateController(HWND(self.0 as *mut _), done.as_raw());
        if r.is_err() { tell(HWND(self.0 as *mut _), FAILED, r); }
        S_OK
    }
}

#[implement(IControllerDone)]
struct ControllerDone(isize);
impl IControllerDone_Impl for ControllerDone_Impl {
    unsafe fn Invoke(&self, code: HRESULT, controller: *mut c_void) -> HRESULT {
        let Some(controller) = borrow::<IController>(controller).filter(|_| code.is_ok()) else { tell(HWND(self.0 as *mut _), FAILED, code); return S_OK };
        if VIEW.with_borrow(|v| matches!(v, Slot::Closed)) { let _ = controller.Close(); return S_OK; }
        let mut raw = std::ptr::null_mut();
        let r = controller.get_CoreWebView2(&mut raw);
        if r.is_err() || raw.is_null() { tell(HWND(self.0 as *mut _), FAILED, r); return S_OK; }
        let page = IPage::from_raw(raw);
        let failed: IProcessFailed = ProcessFailed(self.0).into();
        let mut token = 0;
        let _ = page.add_ProcessFailed(failed.as_raw(), &mut token);
        let mut raw = std::ptr::null_mut();
        if page.get_Settings(&mut raw).is_ok() && !raw.is_null() {
            let s = ISettings::from_raw(raw);
            for off in [s.put_IsWebMessageEnabled(false.into()), s.put_AreDefaultScriptDialogsEnabled(false.into()), s.put_IsStatusBarEnabled(false.into()), s.put_AreDevToolsEnabled(false.into()),
                s.put_AreDefaultContextMenusEnabled(false.into()), s.put_AreHostObjectsAllowed(false.into()), s.put_IsZoomControlEnabled(false.into())] { let _ = off; }
        }
        if let Ok(c) = controller.cast::<IController2>() { let _ = c.put_DefaultBackgroundColor(Color { a: 0, r: 0, g: 0, b: 0 }); }
        VIEW.set(Slot::Open(View { controller, page }));
        tell(HWND(self.0 as *mut _), READY, S_OK);
        S_OK
    }
}

#[implement(IProcessFailed)]
struct ProcessFailed(isize);
impl IProcessFailed_Impl for ProcessFailed_Impl {
    unsafe fn Invoke(&self, _: *mut c_void, _: *mut c_void) -> HRESULT { tell(HWND(self.0 as *mut _), FAILED, E_ABORT); S_OK }
}

fn setting(root: HKEY, key: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut buf = [0u16; 520];
    let mut size = size_of_val(&buf) as u32;
    unsafe { RegGetValueW(root, key, name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) }.is_ok().then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
}

/// Motorun DLL'i. Windows 11'de hazır gelir; yoksa None.
fn engine() -> Option<PathBuf> {
    const ID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    let file = |dir: String| Some(Path::new(&dir).join(r"EBWebView\x64\EmbeddedBrowserWebView.dll")).filter(|p| p.is_absolute() && p.exists());
    [(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node"), (HKEY_CURRENT_USER, "Software")].into_iter().find_map(|(root, base)| {
        let state = HSTRING::from(format!(r"{base}\Microsoft\EdgeUpdate\ClientState\{ID}"));
        let client = HSTRING::from(format!(r"{base}\Microsoft\EdgeUpdate\Clients\{ID}"));
        setting(root, PCWSTR(state.as_ptr()), w!("EBWebView")).and_then(file).or_else(|| {
            let (dir, version) = (setting(root, PCWSTR(client.as_ptr()), w!("location"))?, setting(root, PCWSTR(client.as_ptr()), w!("pv"))?);
            file(format!(r"{dir}\{version}"))
        })
    })
}

type Create = unsafe extern "system" fn(bool, i32, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;

/// Motoru başlatır; sonuç pencereye READY veya FAILED olarak gelir.
pub fn start(window: HWND, data: &Path) -> Result<(), String> {
    let dll = engine().ok_or("Bu bilgisayarda WebView2 bulunamadı. Microsoft Edge'i güncelleyip yeniden dene.")?;
    unsafe {
        let lib = LoadLibraryExW(&HSTRING::from(dll.as_path()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS).map_err(|e| format!("Tarayıcı motoru yüklenemedi: {}", e.message()))?;
        let create = GetProcAddress(lib, s!("CreateWebViewEnvironmentWithOptionsInternal")).ok_or("Tarayıcı motoru bu sürümü desteklemiyor")?;
        let create: Create = std::mem::transmute(create);
        let done: IEnvironmentDone = EnvironmentDone(window.0 as isize).into();
        VIEW.set(Slot::Waiting);
        create(true, 0, HSTRING::from(data).into_param(), std::ptr::null_mut(), done.as_raw()).ok().map_err(|e| format!("Tarayıcı motoru açılamadı: {}", e.message()))
    }
}
trait IntoParam { fn into_param(&self) -> PCWSTR; }
impl IntoParam for HSTRING { fn into_param(&self) -> PCWSTR { PCWSTR(self.as_ptr()) } }

fn with(f: impl FnOnce(&View)) { VIEW.with_borrow(|v| if let Slot::Open(v) = v { f(v) }) }

pub fn open(url: &str, before: &str) { with(|v| unsafe { let _ = v.page.AddScriptToExecuteOnDocumentCreated(HSTRING::from(before).into_param(), std::ptr::null_mut()); let _ = v.page.Navigate(HSTRING::from(url).into_param()); }) }
pub fn run(js: &str) { with(|v| unsafe { let _ = v.page.ExecuteScript(HSTRING::from(js).into_param(), std::ptr::null_mut()); }) }
pub fn visible(on: bool) { with(|v| unsafe { let _ = v.controller.put_IsVisible(on.into()); }) }
pub fn focus() { with(|v| unsafe { let _ = v.controller.MoveFocus(0); }) }
pub fn size(w: i32, h: i32, scale: f64) {
    with(|v| unsafe {
        if let Ok(c) = v.controller.cast::<IController3>() { let _ = c.put_ShouldDetectMonitorScaleChanges(false.into()); let _ = c.put_RasterizationScale(scale); }
        let _ = v.controller.put_Bounds(RECT { left: 0, top: 0, right: w, bottom: h });
    })
}
pub fn close() { if let Slot::Open(v) = VIEW.replace(Slot::Closed) { unsafe { let _ = v.controller.Close(); } } }
