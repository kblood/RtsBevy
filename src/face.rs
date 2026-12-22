//! The icon of the window and of its button in the taskbar: the one that is linked into the program.

use bevy::{ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS};
use winit::{
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::Icon,
};

pub fn face(_here: NonSendMarker, windows: Query<Entity, With<PrimaryWindow>>, mut done: Local<bool>) {
    let (false, Ok(entity)) = (*done, windows.single()) else { return };
    WINIT_WINDOWS.with_borrow(|all| {
        let Some(window) = all.get_window(entity) else { return };
        *done = true;
        if let Ok(icon) = Icon::from_resource(1, None) {
            window.set_window_icon(Some(icon.clone()));
            window.set_taskbar_icon(Some(icon));
        }
    });
}
