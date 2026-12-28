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
        import { Button, CheckBox, ComboBox, DetailsList, ScrollArea, TextArea } from "../ui/aero/index.slint";
        import { TicketRow } from "../ui/types.slint";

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

        export component Scrolls inherits Window {
            width: 100px;
            height: 100px;
            background: #ffffff;
            out property <length> offset: area.offset;
            area := ScrollArea { width: 100px; height: 100px; content-height: 400px; }
        }

        export component Lists inherits Window {
            in property <int> count;
            height: 100px;
            background: #ffffff;
            property <TicketRow> sample: { cells: ["1", "A title"] };
            property <[TicketRow]> few: [root.sample];
            property <[TicketRow]> many: [root.sample, root.sample, root.sample, root.sample, root.sample, root.sample, root.sample, root.sample];
            DetailsList {
                width: 100%;
                height: 100%;
                titles: ["Number", "Title"];
                widths: [50px, 50px];
                rows: root.count == 1 ? root.few : root.many;
                current: 0;
            }
        }

        export component Texts inherits Window {
            width: 200px;
            height: 80px;
            TextArea { width: 100%; height: 100%; text <=> root.text; }
            in-out property <string> text;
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

/// The colors of a part of the window: x, y, width, and height.
fn part(window: &impl ComponentHandle, area: [usize; 4]) -> Vec<[u8; 3]> {
    slint::platform::update_timers_and_animations();
    let picture = window.window().take_snapshot().expect("the window draws");
    let [x, y, width, height] = area;
    let row = picture.width() as usize;
    let pixels = picture.as_slice();
    (y..y + height)
        .flat_map(|line| &pixels[line * row + x..line * row + x + width])
        .map(|p| [p.r, p.g, p.b])
        .collect()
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

#[test]
fn the_thumb_follows_the_wheel_after_a_click_on_the_bar() {
    let bar = [83, 17, 17, 66];
    let window = show(ui::Scrolls::new, 100, 100);
    click(&window, 92.0, 92.0);
    send(&window, WindowEvent::PointerExited);
    let offset = window.get_offset();
    let before = part(&window, bar);
    send(
        &window,
        WindowEvent::PointerScrolled {
            position: LogicalPosition::new(40.0, 50.0),
            delta_x: 0.0,
            delta_y: -150.0,
        },
    );
    send(&window, WindowEvent::PointerExited);
    assert!(window.get_offset() > offset, "the content moves");
    assert_ne!(before, part(&window, bar), "the thumb moves");
}

#[test]
fn the_way_of_a_drag_does_not_change_where_the_thumb_goes() {
    let offset = |points: &[f32]| {
        let window = show(ui::Scrolls::new, 100, 100);
        press(&window, 92.0, 22.0);
        for y in points {
            move_to(&window, 92.0, *y);
        }
        window.get_offset()
    };
    let direct = offset(&[42.0]);
    assert!(direct > 0.0);
    for points in [&[27.0, 32.0, 37.0, 42.0][..], &[52.0, 32.0, 42.0]] {
        let steps = offset(points);
        assert!((direct - steps).abs() < 1.0, "{direct} and {steps}");
    }
}

#[test]
fn the_rows_of_a_list_end_at_the_scroll_bar() {
    // A list with a bar has the same first row as a list with no bar that is
    // 17 pixels less wide.
    let row = [0, 25, 183, 20];
    let narrow = show(ui::Lists::new, 183, 100);
    narrow.set_count(1);
    let wide = show(ui::Lists::new, 200, 100);
    wide.set_count(8);
    assert!(part(&narrow, row) == part(&wide, row));
}

#[test]
fn the_text_of_a_text_area_ends_at_the_scroll_bar() {
    let window = show(ui::Texts::new, 200, 80);
    window.set_text("mm ".repeat(200).into());
    // The strip between the text and the bar.
    let strip = part(&window, [178, 4, 4, 72]);
    assert!(strip.iter().all(|color| *color == strip[0]));
}
