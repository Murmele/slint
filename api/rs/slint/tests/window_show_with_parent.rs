// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

//! `Window::show_with_parent`: the parent link, the fallback for a backend without parent windows,
//! and that a window that is already up can't be given a parent afterwards.

use i_slint_core::window::{WindowAdapter, WindowAdapterInternal, WindowInner};
use slint::PhysicalSize;
use slint::PlatformError;
use slint::platform::WindowEvent;
use slint::platform::software_renderer::SoftwareRenderer;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

slint::slint! {
    #[edition = "1.20"]
    export component MainWindow inherits Window {
        width: 100px;
        height: 100px;
        out property <int> clicks;
        TouchArea {
            clicked => { clicks += 1; }
        }
    }
}

fn has_parent(window: &slint::Window, parent: &slint::Window) -> bool {
    let parent = WindowInner::from_pub(parent).window_adapter();
    WindowInner::from_pub(window).parent_window_adapter().is_some_and(|p| Rc::ptr_eq(&p, &parent))
}

fn click(window: &slint::Window) {
    let position = slint::LogicalPosition::new(50., 50.);
    let button = slint::platform::PointerEventButton::Left;
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
}

#[test]
fn a_window_shown_with_a_parent_does_not_block_it() {
    i_slint_backend_testing::init_no_event_loop();

    let main = MainWindow::new().unwrap();
    main.show().unwrap();
    let other = MainWindow::new().unwrap();
    other.window().show_with_parent(main.window()).unwrap();
    assert!(other.window().is_visible());
    assert!(has_parent(other.window(), main.window()));
    assert!(matches!(
        other.window().show_with_parent(main.window()),
        Err(PlatformError::Unsupported)
    ));

    click(main.window());
    assert_eq!(main.get_clicks(), 1);

    main.hide().unwrap();
    assert!(!other.window().is_visible(), "hiding the parent hides the window");
    assert!(WindowInner::from_pub(other.window()).parent_window_adapter().is_none());
}

#[test]
fn a_window_shown_again_without_a_parent_has_none() {
    i_slint_backend_testing::init_no_event_loop();

    let main = MainWindow::new().unwrap();
    main.show().unwrap();
    let other = MainWindow::new().unwrap();
    other.window().show_with_parent(main.window()).unwrap();
    other.hide().unwrap();
    assert!(main.window().is_visible(), "hiding the window keeps its parent shown");

    other.show().unwrap();
    assert!(WindowInner::from_pub(other.window()).parent_window_adapter().is_none());
    main.hide().unwrap();
    assert!(other.window().is_visible(), "the window is no longer a child of the main window");
}

/// A backend with parent windows: `show_with_parent` shows the window instead of `set_visible`.
struct ParentWindow {
    window: slint::Window,
    renderer: SoftwareRenderer,
    shown_with_parent: Cell<bool>,
    set_visible_calls: Cell<usize>,
}

impl WindowAdapter for ParentWindow {
    fn window(&self) -> &slint::Window {
        &self.window
    }
    fn set_visible(&self, _visible: bool) -> Result<(), PlatformError> {
        self.set_visible_calls.set(self.set_visible_calls.get() + 1);
        Ok(())
    }
    fn size(&self) -> PhysicalSize {
        PhysicalSize::new(100, 100)
    }
    fn renderer(&self) -> &dyn i_slint_core::renderer::Renderer {
        &self.renderer
    }
    fn internal(&self, _: i_slint_core::InternalToken) -> Option<&dyn WindowAdapterInternal> {
        Some(self)
    }
}

impl WindowAdapterInternal for ParentWindow {
    fn show_with_parent(&self, _parent: &slint::Window) -> Result<(), PlatformError> {
        self.shown_with_parent.set(true);
        Ok(())
    }
}

struct ParentPlatform(Rc<RefCell<Vec<Rc<ParentWindow>>>>);
impl slint::platform::Platform for ParentPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let adapter = Rc::new_cyclic(|weak| ParentWindow {
            window: slint::Window::new(weak.clone() as _),
            renderer: SoftwareRenderer::new(),
            shown_with_parent: Cell::new(false),
            set_visible_calls: Cell::new(0),
        });
        self.0.borrow_mut().push(adapter.clone());
        Ok(adapter)
    }
}

#[test]
fn a_backend_with_parent_windows_shows_the_window_itself() {
    let adapters = Rc::new(RefCell::new(Vec::new()));
    slint::platform::set_platform(Box::new(ParentPlatform(adapters.clone()))).unwrap();

    let main = MainWindow::new().unwrap();
    let other = MainWindow::new().unwrap();
    other.window().show_with_parent(main.window()).unwrap();
    let adapter = adapters.borrow()[1].clone();
    assert!(adapter.shown_with_parent.get());
    assert_eq!(adapter.set_visible_calls.get(), 0, "set_visible isn't called");
    assert!(other.window().is_visible());
    assert!(has_parent(other.window(), main.window()));
}
