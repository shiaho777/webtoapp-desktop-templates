use glib::translate::ToGlibPtr;
use gtk::{gdk, glib, prelude::*};

extern "C" {
    fn gdk_wayland_window_set_application_id(
        window: *mut gdk::ffi::GdkWindow,
        id: *const std::ffi::c_char,
    );
}

pub fn protect(window: &tauri::WebviewWindow) -> Result<(), tauri::Error> {
    let widget = window.gtk_window()?;
    let apply = |widget: &gtk::ApplicationWindow| {
        if let Some(surface) = widget.window() {
            if surface.type_().name() == "GdkWaylandWindow" {
                unsafe {
                    gdk_wayland_window_set_application_id(
                        surface.to_glib_none().0,
                        c"io.webtoapp.protected".as_ptr(),
                    )
                }
            }
        }
    };
    apply(&widget);
    widget.connect_realize(apply);
    let view = window.clone();
    widget.connect_key_press_event(move |_, event| {
        if matches!(
            event.keyval(),
            gdk::keys::constants::Print | gdk::keys::constants::Sys_Req
        ) {
            if let Err(e) = view.eval("window.dispatchEvent(new Event('wta-print-shield'))") {
                eprintln!("Cannot shield window: {e}")
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    Ok(())
}
