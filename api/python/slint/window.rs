// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

use pyo3::prelude::*;
use slint_interpreter::ComponentHandle;

use crate::errors::PyPlatformError;
use crate::image::PyImage;

/// A window that renders the scene of a component on the screen.
/// To get the window of a component, use `Component.window`.
#[pyclass(unsendable, name = "Window")]
pub struct PyWindow {
    pub instance: slint_interpreter::Weak<slint_interpreter::ComponentInstance>,
}

#[pymethods]
impl PyWindow {
    /// Shows the window on the screen, with `parent` as parent window.
    ///
    /// The windowing system keeps the window above its parent, and hiding the parent hides the window.
    /// The window doesn't block input to its parent.
    /// If the platform doesn't support parent windows, Slint shows it as a normal window.
    ///
    /// Raises `RuntimeError` if the window is already shown,
    /// or if the component of either window no longer exists.
    fn show_with_parent(&self, parent: &PyWindow) -> PyResult<()> {
        let instance = self.upgrade()?;
        let parent = parent.upgrade()?;
        instance.window().show_with_parent(parent.window()).map_err(PyPlatformError)?;
        Ok(())
    }

    /// Takes a snapshot of the window contents and returns it as an image.
    /// To get a snapshot in the size of your component, show the window first.
    ///
    /// Raises `RuntimeError` if the backend or renderer can't take snapshots,
    /// or if the component of the window no longer exists.
    ///
    /// **Note:** This function can be slow, because it re-renders the scene when needed.
    fn take_snapshot(&self) -> PyResult<PyImage> {
        let instance = self.upgrade()?;
        let pixels = instance.window().take_snapshot().map_err(PyPlatformError)?;
        Ok(slint_interpreter::Image::from_rgba8(pixels).into())
    }
}

impl PyWindow {
    fn upgrade(&self) -> PyResult<slint_interpreter::ComponentInstance> {
        self.instance.upgrade().ok_or_else(|| {
            pyo3::exceptions::PyRuntimeError::new_err(
                "The component of this window no longer exists",
            )
        })
    }
}
