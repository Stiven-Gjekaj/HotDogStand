//! Uses the Aero controls with a pointer and looks at the result. The tests
//! draw without a screen.

use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, PhysicalSize, PlatformError};

/// The windows that hold the controls. The generated code does not follow the
/// lints of this project.
mod ui {
    #![allow(clippy::all, clippy::unwrap_used, clippy::expect_used)]
    slint::slint! {
        import { Button, CheckBox, ComboBox } from "../ui/aero/index.slint";

        export component Clicks inherits Window {
            width: 300px;
            height: 200px;
            out property <int> count;
            out property <bool> checked: box.checked;
            out property <int> chosen: combo.current-index;
            Button { x: 0; y: 0; width: 80px; clicked => { root.count += 1; } }
            box := CheckBox { x: 100px; y: 0; width: 80px; text: "Check"; }
            combo := ComboBox { x: 200px; y: 0; width: 90px; model: ["One", "Two"]; }
        }
    }
}

struct NoScreen;

impl Platform for NoScreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

/// Shows a window of the given size.
fn show<T: ComponentHandle>(new: fn() -> Result<T, PlatformError>, width: u32, height: u32) -> T {
    // The platform belongs to the thread. A second call on the same thread
    // gives an error that has no effect.
    let _ = slint::platform::set_platform(Box::new(NoScreen));
    let window = new().expect("the window opens");
    window.show().expect("the window shows");
    window.window().set_size(PhysicalSize::new(width, height));
    window
}

fn send(window: &impl ComponentHandle, event: WindowEvent) {
    window.window().dispatch_event(event);
    // A handler for a change runs with the timers.
    slint::platform::update_timers_and_animations();
}

fn move_to(window: &impl ComponentHandle, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    send(window, WindowEvent::PointerMoved { position });
}

fn press(window: &impl ComponentHandle, x: f32, y: f32) {
    move_to(window, x, y);
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    send(window, WindowEvent::PointerPressed { position, button });
}

fn release(window: &impl ComponentHandle, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    send(window, WindowEvent::PointerReleased { position, button });
}

fn click(window: &impl ComponentHandle, x: f32, y: f32) {
    press(window, x, y);
    release(window, x, y);
}

#[test]
fn the_first_click_on_a_button_works() {
    let window = show(ui::Clicks::new, 300, 200);
    click(&window, 40.0, 10.0);
    assert_eq!(window.get_count(), 1);
}

#[test]
fn the_first_click_on_a_check_box_works() {
    let window = show(ui::Clicks::new, 300, 200);
    click(&window, 110.0, 9.0);
    assert!(window.get_checked());
}

#[test]
fn the_first_click_on_a_combo_box_opens_the_list() {
    let window = show(ui::Clicks::new, 300, 200);
    click(&window, 220.0, 10.0);
    // The second row of the list, below the box.
    click(&window, 220.0, 55.0);
    assert_eq!(window.get_chosen(), 1);
}
