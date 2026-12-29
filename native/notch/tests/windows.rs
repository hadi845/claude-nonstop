//! The notch on Windows, against a stand-in for the gateway. The pointer and the lock screen are
//! played with messages, so nobody's mouse is moved.
#![cfg(windows)]

mod common;
use common::*;
use std::time::Duration;
use windows::core::{w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

const DOWN: u32 = WM_LBUTTONDOWN;
const UP: u32 = WM_LBUTTONUP;

/// The window that feels the pointer: as large as what's shown, or hidden when nothing is.
struct Touch(HWND);

fn touch_of(pid: u32) -> Touch {
    struct Look {
        pid: u32,
        found: HWND,
    }
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let look = unsafe { &mut *(l.0 as *mut Look) };
        let mut pid = 0;
        let mut class = [0u16; 64];
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
            let n = GetClassNameW(h, &mut class);
            if pid == look.pid && String::from_utf16_lossy(&class[..n as usize]) == "claude-nonstop notch" {
                look.found = h;
            }
        }
        BOOL(1)
    }
    let mut look = Look { pid, found: HWND::default() };
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut look as *mut _ as isize)) };
    Touch(look.found)
}

impl Touch {
    fn area(&self) -> Option<(i32, i32, i32, i32)> {
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.0, &mut r);
            IsWindowVisible(self.0).as_bool().then_some((r.left, r.top, r.right - r.left, r.bottom - r.top))
        }
    }
    fn size(&self) -> Option<(i32, i32)> {
        self.area().map(|(_, _, w, h)| (w, h))
    }
    /// A mouse message at a place on the screen.
    fn mouse(&self, message: u32, x: i32, y: i32) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.0, &mut r);
            let at = ((y - r.top) as u16 as isize) << 16 | (x - r.left) as u16 as isize;
            let _ = SendMessageW(self.0, message, Some(WPARAM(0)), Some(LPARAM(at)));
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    fn tell(&self, message: u32, w: usize) {
        unsafe { SendMessageW(self.0, message, Some(WPARAM(w)), Some(LPARAM(0))) };
        std::thread::sleep(Duration::from_millis(60));
    }
}

fn scale() -> f32 {
    // The test isn't told about scaling, so Windows gives it sizes as if there were none.
    1.0
}

fn started(state: &str, notch: &str) -> (Gateway, Notch, Touch) {
    let g = Gateway::start(&snapshot(state, notch));
    let n = Notch::start(Some(&g));
    wait("its window", || !touch_of(n.id()).0.is_invalid());
    let t = touch_of(n.id());
    (g, n, t)
}

#[test]
fn shows_what_the_gateway_says_and_comes_back_when_it_restarts() {
    let (g, n, t) = started("idle", "");
    wait("the closed notch", || t.size() == Some(((72.0 * scale()) as i32, (28.0 * scale()) as i32)));
    g.send(&snapshot("working", r#","numbers":true"#));
    wait("the number next to it", || t.size() == Some((106, 28)));
    g.send(&snapshot("working", r#","edge":"left""#));
    wait("the left edge", || t.area().is_some_and(|(x, _, w, h)| (x, w, h) == (0, 28, 72)));
    g.send(&snapshot("working", r#","on":false"#));
    wait("it to go when switched off", || t.area().is_none());
    // The gateway goes away, and a new one starts on another port: found by its file alone.
    g.stop();
    let new = Gateway::start(&snapshot("idle", r#","edge":"right""#));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(new.watchers(), 0);
    tell(&n.home, &new);
    wait("the new gateway", || new.watchers() == 1);
    wait("the right edge", || t.area().is_some_and(|(x, _, w, _)| w == 28 && x > 100));
}

#[test]
fn is_dragged_to_another_edge_and_stays_there() {
    let (g, _n, t) = started("idle", "");
    wait("the closed notch", || t.size() == Some((72, 28)));
    let (x, y, w, h) = t.area().unwrap();
    let (cx, cy) = (x + w / 2, y + h / 2);
    // Windows takes the capture away when it notices that no real button is down, which ends the
    // drag. That's the test's trouble only, so it may try again.
    let turned = (0..5).any(|_| {
        wait("it to stand at the top", || t.size() == Some((72, 28)));
        t.mouse(DOWN, cx, cy);
        t.mouse(WM_MOUSEMOVE, cx + 3, cy + 2);
        assert_eq!(t.size(), Some((72, 28)), "a small move is still a click");
        t.mouse(WM_MOUSEMOVE, 60, 300);
        let turned = soon(|| t.size() == Some((28, 72)));
        t.mouse(UP, 60, 300);
        turned
    });
    assert!(turned, "turned for the edge it's nearest to");
    wait("the setting to be kept", || g.asked.lock().unwrap().iter().any(|a| a.starts_with("PATCH /api/settings")));
    let asked = g.asked.lock().unwrap().iter().find(|a| a.starts_with("PATCH")).unwrap().clone();
    assert!(asked.contains(r#""edge":"left""#) && asked.contains(r#""at":0."#), "{asked}");
    assert_eq!(t.area().unwrap().0, 0);
}

#[test]
fn is_gone_while_the_screen_is_locked() {
    let (_g, _n, t) = started("needs", "");
    wait("the closed notch", || t.size() == Some((72, 28)));
    t.tell(WM_WTSSESSION_CHANGE, 7);
    wait("it to go", || t.area().is_none());
    t.tell(WM_WTSSESSION_CHANGE, 8);
    wait("it to come back", || t.size() == Some((72, 28)));
}

#[test]
fn drops_down_over_an_app_for_five_seconds_when_claude_needs_you() {
    // An app's window under the notch: small, at the top, for a few seconds.
    let under = std::thread::spawn(|| unsafe {
        extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> windows::Win32::Foundation::LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let class = w!("claude-nonstop test app");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: class, ..Default::default() });
        let middle = GetSystemMetrics(SM_CXSCREEN) / 2;
        let h = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, class, None, WS_POPUP, middle - 100, 0, 200, 40, None, None, None, None).unwrap();
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        SetTimer(Some(h), 1, 11_000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() && m.message != WM_TIMER {
            DispatchMessageW(&m);
        }
        let _ = DestroyWindow(h);
    });
    std::thread::sleep(Duration::from_millis(300));
    let shrink = r#","over":"shrink""#;
    let (g, _n, t) = started("working", shrink);
    wait("the thin line", || t.size() == Some((56, 8)));
    g.send(&snapshot("needs", shrink));
    wait("it to drop down", || t.size() == Some((72, 28)));
    let from = std::time::Instant::now();
    wait("it to go back", || t.size() == Some((56, 8)));
    let took = from.elapsed().as_secs_f32();
    assert!((4.0..6.0).contains(&took), "after {took} s");
    g.send(&snapshot("needs", r#","over":"hide""#));
    wait("it to hide", || t.area().is_none());
    under.join().unwrap();
}

#[test]
fn a_second_start_does_nothing_and_quit_ends_the_first() {
    let (_g, mut n, _t) = started("idle", "");
    let run = |args: &[&str]| std::process::Command::new(NOTCH).args(args).env("CLAUDE_NONSTOP_HOME", &n.home).status().unwrap();
    assert!(run(&[]).success());
    assert!(n.child.try_wait().unwrap().is_none(), "the first one runs on");
    assert!(run(&["--quit"]).success());
    wait("it to end", || n.child.try_wait().unwrap().is_some());
}
