//! Opens the window, inside the sandbox.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::*;
use gpui_platform_windows::WindowsPlatform;
use pihatu_settings::account::STUDIO_TITLE;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::BOOL;

use crate::assets::Assets;
use crate::failure::Failure;
use crate::helper::Helper;
use crate::sandbox;
use crate::ui::{self, Studio};

pub fn run() -> Result<(), Failure> {
    sandbox::verify()?;
    // A panic ends this process, and the helper then tells the user. It says nothing itself,
    // since its message might quote what was typed.
    std::panic::set_hook(Box::new(|_| {}));

    let helper = Helper::connect().map_err(|_| Failure::NotSandboxed)?;
    let platform = WindowsPlatform::new(false).map_err(graphics)?;
    let failure = Rc::new(RefCell::new(None));
    let failed = failure.clone();
    Application::with_platform(Rc::new(platform))
        .with_assets(Assets)
        .run(move |cx| {
            ui::bind_keys(cx);
            cx.set_reduce_motion(!animations_wanted());
            // Studio does not linger in the background.
            cx.on_window_closed(|cx, _| cx.quit()).detach();

            let opening = cx.open_window(options(cx), |window, cx| {
                cx.new(|cx| Studio::new(Arc::new(helper), window, cx))
            });
            cx.spawn(async move |cx| {
                if let Err(error) = opening.await {
                    failed.replace(Some(graphics(error)));
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    match failure.take() {
        Some(failure) => Err(failure),
        None => Ok(()),
    }
}

/// Whether "Animation effects" is on in the settings of Windows.
fn animations_wanted() -> bool {
    let mut wanted = BOOL(1);
    // SAFETY: this parameter is a `BOOL`, for which `wanted` has the space.
    let _ = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut wanted).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    wanted.as_bool()
}

fn options(cx: &App) -> WindowOptions {
    // SAFETY: a constant.
    let title = unsafe { STUDIO_TITLE.to_string() }.unwrap_or_default();
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1080.), px(740.)),
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(460.))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()), // for the taskbar; the title bar is drawn in `ui::shell`
            appears_transparent: true,
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn graphics(error: impl std::fmt::Display) -> Failure {
    Failure::Graphics(format!("{error:#}"))
}
