//! The desktop behind the widget's panel, blurred. Windows does the blurring, in its own
//! process: this is a window that shows nothing else, right behind the panel's pictures.
//! It's there only while the panel is open.

use super::compose::PICTURES;
use notch_core::motion::Moves;
use notch_core::place::Area;
use std::cell::RefCell;
use windows::core::{Interface, Result, BOOL};
use windows::System::DispatcherQueueController;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_HOSTBACKDROPBRUSH};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionAnimation, Compositor, SpriteVisual};
use windows_numerics::{Vector2, Vector3};

thread_local! {
    /// The compositor wants one of these on its thread, once.
    static QUEUE: RefCell<Option<DispatcherQueueController>> = const { RefCell::new(None) };
}

pub struct Glass {
    hwnd: HWND,
    compositor: Compositor,
    _target: DesktopWindowTarget,
    pane: SpriteVisual,
}

impl Glass {
    /// `window` is the pictures' window, `pane` the panel inside it, both on the screen.
    /// Fails where Windows can't do it (before Windows 11), and then the panel is simply dark.
    pub fn new(inst: windows::Win32::Foundation::HINSTANCE, window: Area, pane: Area, round: f32) -> Result<Glass> {
        unsafe {
            QUEUE.with_borrow_mut(|q| -> Result<()> {
                if q.is_none() {
                    *q = Some(CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_NONE })?);
                }
                Ok(())
            })?;
            let ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT;
            let hwnd = CreateWindowExW(ex, PICTURES, None, WS_POPUP, window.x as i32, window.y as i32, window.w as i32, window.h as i32, None, None, Some(inst), None)?;
            let made = Glass::fill(hwnd, window, pane, round);
            if made.is_err() {
                let _ = DestroyWindow(hwnd);
            }
            let (compositor, target, pane) = made?;
            Ok(Glass { hwnd, compositor, _target: target, pane })
        }
    }

    unsafe fn fill(hwnd: HWND, window: Area, pane: Area, round: f32) -> Result<(Compositor, DesktopWindowTarget, SpriteVisual)> {
        unsafe {
            let on = BOOL(1);
            DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, (&on as *const BOOL).cast(), 4)?;
            let compositor = Compositor::new()?;
            let target = compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)?;
            let v = compositor.CreateSpriteVisual()?;
            v.SetSize(Vector2 { X: pane.w, Y: pane.h })?;
            v.SetOffset(Vector3 { X: pane.x - window.x, Y: pane.y - window.y, Z: 0.0 })?;
            v.SetCenterPoint(Vector3 { X: pane.w / 2.0, Y: pane.h / 2.0, Z: 0.0 })?;
            v.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
            let shape = compositor.CreateRoundedRectangleGeometry()?;
            // Just inside the panel's own edge, so nothing of it shows around the corners.
            shape.SetOffset(Vector2 { X: 0.75, Y: 0.75 })?;
            shape.SetSize(Vector2 { X: pane.w - 1.5, Y: pane.h - 1.5 })?;
            shape.SetCornerRadius(Vector2 { X: round - 0.75, Y: round - 0.75 })?;
            v.SetClip(&compositor.CreateGeometricClipWithGeometry(&shape)?)?;
            target.SetRoot(&v)?;
            Ok((compositor, target, v))
        }
    }

    /// Right behind the window with the pictures.
    pub fn behind(&self, pictures: HWND) {
        let _ = unsafe { SetWindowPos(self.hwnd, Some(pictures), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
    }

    /// Moves exactly like the pictures in front of it: `down` in pixels, then size and light.
    pub fn play(&self, home: f32, down: &Moves, size: &Moves, light: &Moves) -> Result<()> {
        let time = TimeSpan { Duration: (light.end.max(down.end) * 10_000_000.0) as i64 };
        if time.Duration == 0 {
            self.pane.SetOpacity(light.to)?;
            self.pane.SetScale(Vector3 { X: size.to, Y: size.to, Z: 1.0 })?;
            let mut o = self.pane.Offset()?;
            o.Y = home + down.to;
            return self.pane.SetOffset(o);
        }
        const N: usize = 16;
        let c = &self.compositor;
        let even = c.CreateLinearEasingFunction()?;
        let start = |name: &str, a: &CompositionAnimation| self.pane.StartAnimation(&name.into(), a);
        let (fade, grow, drop) = (c.CreateScalarKeyFrameAnimation()?, c.CreateVector3KeyFrameAnimation()?, c.CreateScalarKeyFrameAnimation()?);
        fade.SetDuration(time)?;
        grow.SetDuration(time)?;
        drop.SetDuration(time)?;
        for i in 0..=N {
            let k = i as f32 / N as f32;
            let t = k as f64 * light.end;
            fade.InsertKeyFrameWithEasingFunction(k, light.at(t).clamp(0.0, 1.0), &even)?;
            grow.InsertKeyFrameWithEasingFunction(k, Vector3 { X: size.at(t), Y: size.at(t), Z: 1.0 }, &even)?;
            drop.InsertKeyFrameWithEasingFunction(k, home + down.at(t), &even)?;
        }
        start("Opacity", &fade.cast()?)?;
        start("Scale", &grow.cast()?)?;
        start("Offset.Y", &drop.cast()?)
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.hwnd) };
        let _ = self.compositor.Close();
    }
}
