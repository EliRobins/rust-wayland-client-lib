use crate::{
    config_types::{Role, SurfaceConfig},
    pixels::Pixels,
    c_wrapper,
};

use std::{
    time::Duration,
    ffi, marker,
};

pub struct ClientState<T> {
    ptr: c_wrapper::OpaqueMut,
    pixel_renderer: Box<c_wrapper::PixelRendererBox>,
    role: Role,
    _marker: marker::PhantomData<T>
}

fn construct_pixel_renderer_box<T: 'static>(render_pixels: impl Fn(&mut Pixels, &mut T) + 'static) -> c_wrapper::PixelRendererBox {
    use std::slice;

    let pixel_renderer_box = move |pixels: *mut u32, width: u32, height: u32, data: *mut ffi::c_void| {
        let pixels_slice = unsafe {
            slice::from_raw_parts_mut(pixels, (width * height) as usize)
        };

        let mut pixels = Pixels::new(pixels_slice, width as usize, height as usize);

        let data_reference = unsafe {
            data.cast::<T>().as_mut().expect("data pointer should be valid")
        };

        render_pixels(&mut pixels, data_reference);
    };

    Box::new(pixel_renderer_box)
}

#[allow(dead_code)]
impl<T: 'static> ClientState<T> {
    /// Initialize the client state based on a config and a pointer to user data
    pub fn new(user_data: &mut T, config: &SurfaceConfig, render_pixels: impl Fn(&mut Pixels, &mut T) + 'static) -> Self {
        use std::ptr;

        let (c_width, c_height) = (config.width, config.height);
        let c_user_data = ptr::from_mut(user_data).cast::<ffi::c_void>();

        let pixel_renderer = Box::new(construct_pixel_renderer_box(render_pixels));
        let raw_pixel_renderer = Box::into_raw(pixel_renderer);
        let c_pixel_renderer = raw_pixel_renderer.cast_const().cast::<ffi::c_void>();

        let c_config = ptr::from_ref(config).cast::<ffi::c_void>();

        let client_state = unsafe {
            c_wrapper::init_client(c_width, c_height, c_user_data, c_pixel_renderer, c_config)
        };

        Self {
            ptr: client_state,
            pixel_renderer: unsafe { Box::from_raw(raw_pixel_renderer) },
            role: config.role_config.as_role(),
            _marker: marker::PhantomData,
        }
    }

    /// Requests to set the size of the display.
    /// # Arguments
    ///
    /// `width` - How wide in pixels the display should request to be set to.
    /// `height` - How high in pixels the display should request to be set to.
    pub fn set_size(&mut self, width: u32, height: u32) {
        match self.role {
            Role::LayerSurface => {
                unsafe {
                    c_wrapper::layer_surface_set_size(self.ptr, width, height);
                }
            },
        }
    }

    /// A blocking check for whether or not the display should close. This will block
    /// until the next frame is ready.
    /// # Returns
    ///
    /// `bool` - If the display should close.
    #[must_use]
    pub fn should_close(&mut self) -> bool {
        let closed = unsafe {
            c_wrapper::get_closed(self.ptr.as_const())
        };

        let display_dispatch = unsafe {
            c_wrapper::display_dispatch(self.ptr)
        };

        // Either we know we should close because the compositor told us (`closed`)
        // or we know we should close because `display_dispatch` failed (returned -1)
        closed || display_dispatch == -1
    }

    /// Gets the time of the last frame.
    /// # Returns
    ///
    /// `u32` - The time at which the last frame occured.
    #[must_use]
    pub fn last_frame_time(&self) -> u32 {
        unsafe {
            c_wrapper::get_last_frame_time(self.ptr.as_const())
        }
    }

    /// Gets the duration of the last frame.
    /// # Returns
    ///
    /// `Duration` - A duration representing how long the last frame took.
    #[must_use]
    pub fn dt(&self) -> Duration {
        let frame_time = unsafe {
            c_wrapper::get_dt(self.ptr.as_const())
        };
        Duration::from_millis(u64::from(frame_time))
    }

    /// Gets the width of the display.
    /// # Returns
    ///
    /// `u32` - The width in pixels of the display
    #[must_use]
    pub fn width(&self) -> u32 {
        unsafe {
            c_wrapper::get_width(self.ptr.as_const())
        }
    }

    /// Gets the height of the display.
    /// # Returns
    ///
    /// `u32` - The height in pixels of the display
    #[must_use]
    pub fn height(&self) -> u32 {
        unsafe {
            c_wrapper::get_height(self.ptr.as_const())
        }
    }

    /// Gets if the client's pixel buffer should be redrawn on the next frame.
    /// # Returns
    /// 
    /// `bool` - Whether or not the pixel renderer should be called again.
    #[must_use]
    pub fn changed(&self) -> bool {
        unsafe {
            c_wrapper::get_changed(self.ptr.as_const())
        }
    }

    /// Flags that the client's pixel renderer should be called.
    /// This needs to be called every time the screen should be redrawn.
    pub fn set_changed(&mut self) {
        unsafe {
            c_wrapper::set_changed(self.ptr, true);
        }
    }
}

impl<T> Drop for ClientState<T> {
    fn drop(&mut self) {
        unsafe {
            // Destroys the client, setting it completely empty and destroying the necessary components
            c_wrapper::destroy(self.ptr);
        }

        // Make sure the pixel renderer is dropped
        let _ = self.pixel_renderer;
    }
}
